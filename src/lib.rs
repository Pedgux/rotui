mod buffer;
mod cell;
mod frame;
mod helper;
mod layout;
mod renderer;
mod screen;
mod widget;

pub use buffer::Buffer;
pub use cell::{Cell, Color};
pub use frame::Frame;
pub use layout::Rect;
pub use renderer::Renderer;
pub use widget::{Block, Border, Style, Widget};

// --note to self--
// let's try to make something like layouts & widgets here sometime.
// decoupling all that from "buffer.rs". It should only have like the basic buffer handling stuff
// which the widgets would then use. Widgets have a parent layout, which like tells em where to go or something. Would be neat.
// --end note--
