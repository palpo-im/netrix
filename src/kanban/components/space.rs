use makepad_widgets::*;
use crate::models::State;

live_design! {
    use link::theme::*;
    use link::widgets::*;
    use crate::components::card_list::CardList;

    pub SpaceColumn = {{SpaceColumn}} {
        <RoundedView> {
            width: 300,
            height: 600,
            padding: 15,
            flow: Down,
            spacing: 10,
            draw_bg: {
                color: #E8F4FDFF
            }

            <RoundedView> {
                width: Fill,
                height: Fit,
                flow: Right,
                align: {y: 0.5},

                space_title_input = <TextInput> {
                    width: Fill,
                    height: 35,
                    text: "Space Title",
                    draw_text: {
                        color: #333333FF,
                        text_style: {
                            font_size: 18.0,
                        }
                    }
                    draw_bg: {
                        color: #F8F9FAFF
                    }
                    draw_cursor: {
                        color: #333333FF
                    }
                }
            }

            <ScrollXYView> {
                width: Fill,
                height: Fill,
                flow: Down,
                scroll_bars: <ScrollBars> {
                    show_scroll_x: false,
                    show_scroll_y: true,
                }

                <CardList> {}
            }

            create_button = <Button> {
                text: "Create Card",
                width: 120,
                height: 40,
                margin: {top: 10}
            }
        }
    }

    pub SpaceList = {{SpaceList}} {
        spaces = <PortalList> {
            flow: Right,
            spacing: 20,

            Space = <SpaceColumn> {}
        }
    }
}

#[derive(Live, LiveHook, Widget)]
pub struct SpaceColumn {
    #[deref]
    view: View,
    #[rust]
    space_idx: Option<usize>,
}

impl Widget for SpaceColumn {
    fn handle_event(&mut self, cx: &mut Cx, event: &Event, scope: &mut Scope) {
        self.view.handle_event(cx, event, scope);
        
        if let Event::Actions(actions) = event {
            if let Some(text) = self.view.text_input(id!(space_title_input)).changed(actions) {
                if let Some(space_idx) = self.space_idx {
                    let state = scope.data.get_mut::<State>().unwrap();
                    
                    if space_idx < state.spaces_data.len() {
                        let space_id = state.spaces_data[space_idx].id;
                    }
                }
            }
            
            if let Some((text, _)) = self.view.text_input(id!(space_title_input)).returned(actions) {
                if let Some(space_idx) = self.space_idx {
                    let state = scope.data.get_mut::<State>().unwrap();
                    
                    if space_idx < state.spaces_data.len() {
                        let space_id = state.spaces_data[space_idx].id;
                        let current_title = &state.spaces_data[space_idx].title;
                        
                        if text.trim() != current_title && !text.trim().is_empty() {
                            state.pending_space_update = Some((space_id, text.trim().to_string()));
                        }
                    }
                }
            } 
        }
        
      
        if let Event::Actions(actions) = event {
            if self.view.button(id!(create_button)).clicked(actions) {
                
                if let Some(space_idx) = self.space_idx {
                    let state = scope.data.get_mut::<State>().unwrap();
                    
                    if space_idx < state.spaces_data.len() {
                        let space_id = state.spaces_data[space_idx].id;
                        let space_title = &state.spaces_data[space_idx].title;
                        
                        state.new_card_inputs.insert(space_id, String::new());
                        cx.redraw_all();
                    }
                }
            }
        }
    }

    fn draw_walk(&mut self, cx: &mut Cx2d, scope: &mut Scope, walk: Walk) -> DrawStep {
        if let Some(space_idx) = scope.props.get::<usize>() {
            self.space_idx = Some(*space_idx);
        }
        
        self.view.draw_walk(cx, scope, walk)
    }
}

#[derive(Live, LiveHook, Widget)]
pub struct SpaceList {
    #[deref]
    view: View,
}

impl Widget for SpaceList {
    fn handle_event(&mut self, cx: &mut Cx, event: &Event, scope: &mut Scope) {
        self.view.handle_event(cx, event, scope);
    }

    fn draw_walk(&mut self, cx: &mut Cx2d, scope: &mut Scope, walk: Walk) -> DrawStep {
        while let Some(item) = self.view.draw_walk(cx, scope, walk).step() {
            let state = scope.data.get_mut::<State>().unwrap();

            if let Some(mut list) = item.as_portal_list().borrow_mut() {
                list.set_item_range(cx, 0, state.spaces_data.len());

                while let Some(space_idx) = list.next_visible_item(cx) {
                    if space_idx >= state.spaces_data.len() {
                        continue;
                    }

                    let space_item = list.item(cx, space_idx, live_id!(Space));
                    let space = &state.spaces_data[space_idx];
                    
                    let current_text = space_item.text_input(id!(space_title_input)).text();
                    if current_text.is_empty() {
                        space_item
                            .text_input(id!(space_title_input))
                            .set_text(cx, &space.title);
                    }
                    
                    let colors = [
                        0xE8F4FDFFu32,
                        0xF0FDF4FFu32,
                        0xFEF3C7FFu32,
                        0xFDF2F8FFu32,
                        0xF3E8FFFFu32,
                        0xFFF1F2FFu32,
                        0xE0F2FEFFu32, 
                        0xF0FFF4FFu32,
                    ];
                    let color_index = space_idx % colors.len();
                    let bg_color = colors[color_index];

                    space_item.apply_over(
                        cx,
                        live! {
                            draw_bg: {
                                color: (bg_color)
                            }
                        },
                    );
                    
                    let mut space_scope = Scope::with_data_props(state, &space_idx);
                    space_item.draw_all(cx, &mut space_scope);
                }
            }
        }
        DrawStep::done()
    }
}


