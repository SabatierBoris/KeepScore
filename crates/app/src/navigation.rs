//! Which page each route opens.

use dioxus::prelude::*;

use crate::pages::{About, MatchList};

#[derive(Clone, Debug, PartialEq, Routable)]
pub enum Route {
    #[route("/")]
    MatchList {},
    #[route("/about")]
    About {},
}
