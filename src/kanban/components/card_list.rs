use makepad_widgets::*;
use crate::models::State;

live_design! {
    use link::theme::*;
    use link::widgets::*;
    use crate::components::card_item::CardItem;

    pub CardList = {{CardList}} {
        <View> {
            width: Fill,
            height: Fill,
            flow: Down,
            spacing: 5,
            
            cards = <PortalList> {
                flow: Down,
                spacing: 5,

                Card = <CardItem> {}
            }
            
            new_card_input = <View> {
                width: Fill,
                height: Fit,
                margin: {bottom: 8, top: 5},
                padding: 10,
                flow: Down,
                spacing: 5,
                visible: false,

                <RoundedView> {
                    width: Fill,
                    height: 40,
                    draw_bg: {
                        color: #F0F8FFFF
                    }
                    
                    new_card_text_input = <TextInput> {
                        width: Fill,
                        height: Fill,
                        text: "",
                        draw_text: {
                            color: #333333FF,
                            text_style: {
                                font_size: 14.0,
                            }
                        }
                        draw_bg: {
                            color: #FFFFFFFF
                        }
                        draw_cursor: {
                            color: #333333FF
                        }
                    }
                }
                
                <Label> {
                    text: "Enter card title, press Enter to save",
                    draw_text: {
                        color: #888888FF,
                        text_style: {
                            font_size: 11.0,
                        }
                    }
                }
            }
        }
    }
}

#[derive(Live, LiveHook, Widget)]
pub struct CardList {
    #[deref]
    view: View,
    #[rust]
    space_idx: Option<usize>,
}

impl Widget for CardList {
    fn handle_event(&mut self, cx: &mut Cx, event: &Event, scope: &mut Scope) {
        self.view.handle_event(cx, event, scope);
        
        if let Event::Actions(actions) = event {
            if let Some(text) = self.view.text_input(id!(new_card_text_input)).changed(actions) {
                let state = scope.data.get_mut::<State>().unwrap();
                
                let space_id = if let Some(space_idx) = self.space_idx {
                    if space_idx < state.spaces_data.len() {
                        state.spaces_data[space_idx].id
                    } else {
                        if !state.spaces_data.is_empty() {
                            state.spaces_data[0].id
                        } else {
                            return;
                        }
                    }
                } else {
                    if !state.spaces_data.is_empty() {
                        state.spaces_data[0].id
                    } else {
                        return;
                    }
                };
                
                state.new_card_inputs.insert(space_id, text.clone());
            }
            
            if let Some((text, _)) = self.view.text_input(id!(new_card_text_input)).returned(actions) {
                if !text.trim().is_empty() {
                    let state = scope.data.get_mut::<State>().unwrap();
                    
                    let space_id = if let Some(space_idx) = self.space_idx {
                        if space_idx < state.spaces_data.len() {
                            state.spaces_data[space_idx].id
                        } else {
                            if !state.spaces_data.is_empty() {
                                state.spaces_data[0].id
                            } else {
                                return; 
                            }
                        }
                    } else {
                        if !state.spaces_data.is_empty() {
                            state.spaces_data[0].id
                        } else {
                            return;
                        }
                    };
                    
                    state.pending_create_card = Some((space_id, text.trim().to_string()));
                    self.view.text_input(id!(new_card_text_input)).set_text(cx, "");
                    state.new_card_inputs.remove(&space_id);
                }
            }
        }
    }

    fn draw_walk(&mut self, cx: &mut Cx2d, scope: &mut Scope, walk: Walk) -> DrawStep {
        if let Some(space_idx) = scope.props.get::<usize>() {
            self.space_idx = Some(*space_idx);
        }
        
        let (_space_idx, _space_id, has_new_input, current_text, cards_data) = {
            let state = scope.data.get_mut::<State>().unwrap();
            
            let (space_idx, space_id) = if let Some(space_idx) = self.space_idx {
                if space_idx < state.spaces_data.len() {
                    (space_idx, state.spaces_data[space_idx].id)
                } else {
                    if !state.spaces_data.is_empty() {
                        (0, state.spaces_data[0].id)
                    } else {
                        return DrawStep::done();
                    }
                }
            } else {
                if !state.spaces_data.is_empty() {
                    (0, state.spaces_data[0].id)
                } else {
                    return DrawStep::done();
                }
            };
            
            let has_new_input = state.new_card_inputs.contains_key(&space_id);
            let default_text = String::new();
            let current_text = state.new_card_inputs.get(&space_id).unwrap_or(&default_text).clone();
            let cards_data = state.spaces_data[space_idx].cards.clone();
            
            (space_idx, space_id, has_new_input, current_text, cards_data)
        };
        
        if has_new_input {
            self.view.view(id!(new_card_input)).apply_over(cx, live! { visible: true });
            
            let text_input = self.view.text_input(id!(new_card_text_input));
            text_input.set_text(cx, &current_text);
        } else {
            self.view.view(id!(new_card_input)).apply_over(cx, live! { visible: false });
        }

        while let Some(item) = self.view.draw_walk(cx, scope, walk).step() {
            if let Some(mut list) = item.as_portal_list().borrow_mut() {
                list.set_item_range(cx, 0, cards_data.len());

                while let Some(card_idx) = list.next_visible_item(cx) {
                    if card_idx >= cards_data.len() {
                        continue;
                    }

                    let card_item = list.item(cx, card_idx, live_id!(Card));
                    let card = &cards_data[card_idx];
                    
                 
                    let current_text = card_item.text_input(id!(card_title_input)).text();
                    if current_text.is_empty() {
                        card_item
                            .text_input(id!(card_title_input))
                            .set_text(cx, &card.title);
                    }
                    
                    
                    let tags_text = if card.tags.is_empty() {
                        "No tags".to_string()
                    } else {
                        card.tags
                            .iter()
                            .map(|tag| tag.title.clone())
                            .collect::<Vec<_>>()
                            .join(", ")
                    };
                    card_item
                        .label(id!(card_tags))
                        .set_text(cx, &format!("Tags: {}", tags_text));
                    
                    let mut card_scope = Scope::with_data_props(scope.data.get_mut::<State>().unwrap(), &card.id);
                    card_item.draw_all(cx, &mut card_scope);
                }
            }
        }
        DrawStep::done()
    }
}
