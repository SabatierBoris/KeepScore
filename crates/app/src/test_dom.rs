//! The elements that the app draws, kept in memory so that tests can find and use them.

use std::collections::{HashMap, HashSet};

use dioxus::core::{
    AttributeValue, ElementId, Template, TemplateAttribute, TemplateNode, WriteMutations,
};

#[derive(Default)]
struct Node {
    parent: Option<usize>,
    children: Vec<usize>,
    is_element: bool,
    text: String,
    attributes: HashMap<&'static str, String>,
    listeners: HashSet<&'static str>,
    id: Option<ElementId>,
}

/// Follows the instructions of Dioxus the way its script in the web view does.
pub struct TestDom {
    nodes: Vec<Node>,
    ids: HashMap<ElementId, usize>,
    stack: Vec<usize>,
}

impl Default for TestDom {
    fn default() -> Self {
        Self {
            nodes: vec![Node::default()],
            ids: HashMap::from([(ElementId(0), 0)]),
            stack: vec![],
        }
    }
}

impl TestDom {
    /// The element called `name` that listens to `event`, or whose ancestor does.
    pub fn find(&self, event: &str, name: &str) -> ElementId {
        let mut names = vec![];
        for node in self.visible() {
            if !self.nodes[node].listeners.contains(event) {
                continue;
            }
            if self.name(node) == name {
                assert!(!self.is_disabled(node), "{name:?} is disabled");
                return self.nodes[node].id.expect("a listener needs an ID");
            }
            names.push(self.name(node));
        }
        panic!("nothing called {name:?} listens to {event}, only {names:?}");
    }

    pub fn is_disabled(&self, node: usize) -> bool {
        self.nodes[node]
            .attributes
            .get("disabled")
            .is_some_and(|value| value == "true")
    }

    /// What a screen reader calls the element.
    fn name(&self, node: usize) -> String {
        match self.nodes[node].attributes.get("aria-label") {
            Some(label) => label.clone(),
            None => self.text(node),
        }
    }

    /// The texts inside, with a space between elements.
    fn text(&self, node: usize) -> String {
        let node = &self.nodes[node];
        let mut text = node.text.clone();
        for child in &node.children {
            let inner = self.text(*child);
            if self.nodes[*child].is_element && !text.is_empty() && !inner.is_empty() {
                text.push(' ');
            }
            text += &inner;
        }
        text
    }

    /// The nodes on the page, from top to bottom.
    fn visible(&self) -> Vec<usize> {
        let mut visible = vec![];
        let mut waiting = vec![0];
        while let Some(node) = waiting.pop() {
            visible.push(node);
            waiting.extend(self.nodes[node].children.iter().rev());
        }
        visible
    }

    fn add(&mut self, node: Node) -> usize {
        self.nodes.push(node);
        self.nodes.len() - 1
    }

    fn load(&mut self, template: &TemplateNode) -> usize {
        match template {
            TemplateNode::Element {
                attrs, children, ..
            } => {
                let attributes = attrs.iter().filter_map(|attribute| match attribute {
                    TemplateAttribute::Static { name, value, .. } => {
                        Some((*name, value.to_string()))
                    }
                    TemplateAttribute::Dynamic { .. } => None,
                });
                let node = self.add(Node {
                    is_element: true,
                    attributes: attributes.collect(),
                    ..Node::default()
                });
                let children = children.iter().map(|child| self.load(child)).collect();
                self.adopt(node, 0, children);
                node
            }
            TemplateNode::Text { text } => self.add(Node {
                text: text.to_string(),
                ..Node::default()
            }),
            TemplateNode::Dynamic { .. } => self.add(Node::default()),
        }
    }

    fn give_id(&mut self, node: usize, id: ElementId) {
        self.nodes[node].id = Some(id);
        self.ids.insert(id, node);
    }

    fn descendant(&self, path: &[u8]) -> usize {
        let top = *self.stack.last().unwrap();
        path.iter().fold(top, |node, index| {
            self.nodes[node].children[*index as usize]
        })
    }

    fn pop(&mut self, count: usize) -> Vec<usize> {
        self.stack.split_off(self.stack.len() - count)
    }

    fn adopt(&mut self, parent: usize, position: usize, children: Vec<usize>) {
        for child in &children {
            self.detach(*child);
            self.nodes[*child].parent = Some(parent);
        }
        self.nodes[parent]
            .children
            .splice(position..position, children);
    }

    fn detach(&mut self, node: usize) {
        if let Some(parent) = self.nodes[node].parent.take() {
            self.nodes[parent].children.retain(|child| *child != node);
        }
    }

    fn insert_beside(&mut self, node: usize, offset: usize, new: Vec<usize>) {
        new.iter().for_each(|child| self.detach(*child));
        let parent = self.nodes[node].parent.expect("the node is on the page");
        let siblings = &self.nodes[parent].children;
        let position = siblings
            .iter()
            .position(|sibling| *sibling == node)
            .unwrap();
        self.adopt(parent, position + offset, new);
    }
}

impl WriteMutations for TestDom {
    fn append_children(&mut self, id: ElementId, m: usize) {
        let children = self.pop(m);
        let parent = self.ids[&id];
        self.adopt(parent, self.nodes[parent].children.len(), children);
    }

    fn assign_node_id(&mut self, path: &'static [u8], id: ElementId) {
        self.give_id(self.descendant(path), id);
    }

    fn create_placeholder(&mut self, id: ElementId) {
        self.create_text_node("", id);
    }

    fn create_text_node(&mut self, value: &str, id: ElementId) {
        let node = self.add(Node {
            text: value.to_string(),
            ..Node::default()
        });
        self.give_id(node, id);
        self.stack.push(node);
    }

    fn load_template(&mut self, template: Template, index: usize, id: ElementId) {
        let node = self.load(&template.roots[index]);
        self.give_id(node, id);
        self.stack.push(node);
    }

    fn replace_node_with(&mut self, id: ElementId, m: usize) {
        let new = self.pop(m);
        let old = self.ids[&id];
        self.insert_beside(old, 0, new);
        self.detach(old);
    }

    fn replace_placeholder_with_nodes(&mut self, path: &'static [u8], m: usize) {
        let new = self.pop(m);
        let old = self.descendant(path);
        self.insert_beside(old, 0, new);
        self.detach(old);
    }

    fn insert_nodes_after(&mut self, id: ElementId, m: usize) {
        let new = self.pop(m);
        self.insert_beside(self.ids[&id], 1, new);
    }

    fn insert_nodes_before(&mut self, id: ElementId, m: usize) {
        let new = self.pop(m);
        self.insert_beside(self.ids[&id], 0, new);
    }

    fn set_attribute(
        &mut self,
        name: &'static str,
        _: Option<&'static str>,
        value: &AttributeValue,
        id: ElementId,
    ) {
        let attributes = &mut self.nodes[self.ids[&id]].attributes;
        match value {
            AttributeValue::Text(text) => attributes.insert(name, text.clone()),
            AttributeValue::Bool(value) => attributes.insert(name, value.to_string()),
            AttributeValue::Int(value) => attributes.insert(name, value.to_string()),
            AttributeValue::Float(value) => attributes.insert(name, value.to_string()),
            _ => attributes.remove(name),
        };
    }

    fn set_node_text(&mut self, value: &str, id: ElementId) {
        self.nodes[self.ids[&id]].text = value.to_string();
    }

    fn create_event_listener(&mut self, name: &'static str, id: ElementId) {
        self.nodes[self.ids[&id]].listeners.insert(name);
    }

    fn remove_event_listener(&mut self, name: &'static str, id: ElementId) {
        self.nodes[self.ids[&id]].listeners.remove(name);
    }

    fn remove_node(&mut self, id: ElementId) {
        self.detach(self.ids[&id]);
    }

    fn push_root(&mut self, id: ElementId) {
        self.stack.push(self.ids[&id]);
    }
}
