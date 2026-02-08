use makepad_widgets::*;

live_design! {
    use link::theme::*;
    use link::widgets::*;
    
    pub CardInfoSection = <View> {
        width: Fill,
        height: Fit,
        flow: Down,
        spacing: 15,
        
        <View> {
            width: Fill,
            height: Fit,
            flow: Down,
            spacing: 5,

            <Label> {
                width: Fill,
                height: Fit,
                text: "Title"
                draw_text: {
                    color: #666666
                    text_style: {
                        font_size: 14.0
                    }
                }
            }

            card_title = <Label> {
                width: Fill,
                height: Fit,
                text: "Card Title"
                draw_text: {
                    color: #333333
                    text_style: {
                        font_size: 16.0
                    }
                }
            }
        }
        
        <View> {
            width: Fill,
            height: Fit,
            flow: Down,
            spacing: 5,

            <View> {
                width: Fill,
                height: Fit,
                flow: Right,
                spacing: 10,
                align: {y: 0.5}

                <Label> {
                    width: Fill,
                    height: Fit,
                    text: "Description"
                    draw_text: {
                        color: #666666
                        text_style: {
                            font_size: 14.0
                        }
                    }
                }

                edit_description_button = <Button> {
                    width: 60,
                    height: 25,
                    text: "Edit"
                    draw_bg: {
                        color: #45B7D1
                    }
                    draw_text: {
                        color: #FFFFFF
                        text_style: {
                            font_size: 12.0
                        }
                    }
                }
            }
            
            card_description_label = <Label> {
                width: Fill,
                height: Fit,
                text: "No description"
                draw_text: {
                    color: #333333
                    text_style: {
                        font_size: 14.0
                    }
                }
            }
            
            description_edit_container = <View> {
                width: Fill,
                height: Fit,
                flow: Down,
                spacing: 5,
                visible: false,

                card_description_input = <TextInput> {
                    width: Fill,
                    height: 80,
                    text: "",
                    draw_text: {
                        color: #333333
                        text_style: {
                            font_size: 14.0
                        }
                    }
                    draw_bg: {
                        color: #F8F9FA
                    }
                    draw_cursor: {
                        color: #333333
                    }
                }

                <View> {
                    width: Fill,
                    height: Fit,
                    flow: Right,
                    spacing: 10,

                    save_description_button = <Button> {
                        width: 60,
                        height: 30,
                        text: "Save"
                        draw_bg: {
                            color: #45B7D1
                        }
                        draw_text: {
                            color: #FFFFFF
                            text_style: {
                                font_size: 12.0
                            }
                        }
                    }

                    cancel_description_button = <Button> {
                        width: 60,
                        height: 30,
                        text: "Cancel"
                        draw_bg: {
                            color: #95A5A6
                        }
                        draw_text: {
                            color: #FFFFFF
                            text_style: {
                                font_size: 12.0
                            }
                        }
                    }
                }
            }
        }
        
        <View> {
            width: Fill,
            height: Fit,
            flow: Down,
            spacing: 5,

            <Label> {
                width: Fill,
                height: Fit,
                text: "Status"
                draw_text: {
                    color: #666666
                    text_style: {
                        font_size: 14.0
                    }
                }
            }

            card_status = <Label> {
                width: Fill,
                height: Fit,
                text: "In Progress"
                draw_text: {
                    color: #333333
                    text_style: {
                        font_size: 14.0
                    }
                }
            }
        }
    }
}
