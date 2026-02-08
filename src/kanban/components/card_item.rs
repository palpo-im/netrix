use makepad_widgets::*;
use crate::models::State;

live_design! {
    use link::theme::*;
    use link::widgets::*;

    pub CardItem = {{CardItem}} {
        <RoundedView> {
            width: Fill,
            height: 100,
            margin: {bottom: 10},
            padding: 15,
            flow: Down,
            spacing: 8,
            draw_bg: {
                color: #FFFFFFFF
            }

            <RoundedView> {
                width: Fill,
                height: Fit,
                flow: Right,
                align: {y: 0.5},

                card_title_input = <TextInput> {
                    width: Fill,
                    height: 35,
                    text: "Card Title",
                    draw_text: {
                        color: #333333FF,
                        text_style: {
                            font_size: 16.0,
                        }
                    }
                    draw_bg: {
                        color: #F8F9FAFF
                    }
                    draw_cursor: {
                        color: #333333FF
                    }
                }

                <View> {
                    width: Fill,
                    height: Fit,
                    flow: Right,
                    spacing: 5,

                    detail_btn = <Button> {
                        width: 50,
                        height: 30,
                        text: "Details",
                        draw_bg: {
                            color: #x4ECDC4
                        }
                        draw_text: {
                            color: #FFFFFF
                        }
                    }

                    delete_card_btn = <Button> {
                        width: 50,
                        height: 30,
                        text: "Delete",
                        draw_bg: {
                            color: #FF6B6BFF
                        }
                        draw_text: {
                            color: #FFFFFFFF
                        }
                    }
                }
            }

            card_tags = <Label> {
                width: Fill,
                height: 20,
                text: "Tags",
                draw_text: {
                    color: #666666FF,
                    text_style: {
                        font_size: 12.0,
                    }
                }
            }
        }
    }
}

#[derive(Live, LiveHook, Widget)]
pub struct CardItem {
    #[deref]
    view: View,
    #[rust]
    card_id: Option<i64>,
}

impl Widget for CardItem {
    fn handle_event(&mut self, cx: &mut Cx, event: &Event, scope: &mut Scope) {
        self.view.handle_event(cx, event, scope);
        
        if let Event::Actions(actions) = event {
            
            if let Some((text, _)) = self.view.text_input(id!(card_title_input)).returned(actions) {
                if let Some(card_id) = self.card_id {
                    let state = scope.data.get_mut::<State>().unwrap();
                    
                    let current_title = state.card_original_texts.get(&card_id).cloned().unwrap_or_default();
                    
                    if text.trim() != current_title && !text.trim().is_empty() {
                        state.pending_card_update = Some((card_id, text.trim().to_string()));
                    }
                }
            }
            
            if self.view.button(id!(detail_btn)).clicked(actions) {
                if let Some(card_id) = self.card_id {
                    let state = scope.data.get_mut::<State>().unwrap();
                    state.pending_detail_card_id = Some(card_id);
                    cx.redraw_all();
                }
            }
            
            if self.view.button(id!(delete_card_btn)).clicked(actions) {
                if let Some(card_id) = self.card_id {
                    let state = scope.data.get_mut::<State>().unwrap();
                    state.pending_delete_card_id = Some(card_id);
                }
            }
        }
    }

    fn draw_walk(&mut self, cx: &mut Cx2d, scope: &mut Scope, walk: Walk) -> DrawStep {
        if let Some(card_id) = scope.props.get::<i64>() {
            self.card_id = Some(*card_id);
        }
        
        self.view.draw_walk(cx, scope, walk)
    }
}
