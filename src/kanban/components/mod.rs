use makepad_widgets::*;

pub mod space;
pub mod card_list;
pub mod card_item;
pub mod card_modal;
pub mod modal_header;
pub mod card_info_section;
pub mod tag_section;
pub mod todo_section;
pub mod active_section;

pub use space::*;
pub use card_list::*;

pub fn live_design(cx: &mut Cx) {
    space::live_design(cx);
    card_list::live_design(cx);
    card_item::live_design(cx);
    modal_header::live_design(cx);
    card_info_section::live_design(cx);
    tag_section::live_design(cx);
    todo_section::live_design(cx);
    active_section::live_design(cx);
    
    card_modal::live_design(cx);
}