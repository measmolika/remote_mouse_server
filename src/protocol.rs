use serde::Deserialize;

#[derive(Debug, Deserialize)]
#[serde(tag = "type")]
pub enum ClientMessage {
    #[serde(rename = "move")]
    Move {
        dx: f64,
        dy: f64,
    },

    #[serde(rename = "left_click")]
    LeftClick,

    #[serde(rename = "right_click")]
    RightClick,
}