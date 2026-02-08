use makepad_widgets::*;

live_design! {
    use link::theme::*;
    use link::widgets::*;
    
    pub TagSection = <View> {
        width: Fill,
        height: Fit,
        flow: Down,
        spacing: 5,

        <Label> {
            width: Fill,
            height: Fit,
            text: "Tags"
            draw_text: {
                color: #666666
                text_style: {
                    font_size: 14.0
                }
            }
        }

        <View> {
            width: Fill,
            height: Fit,
            flow: Right,
            spacing: 10,
            align: {y: 0.5}

            card_tags = <Label> {
                width: Fill,
                height: Fit,
                text: "No tags"
                draw_text: {
                    color: #333333
                    text_style: {
                        font_size: 14.0
                    }
                }
            }

            add_tag_button = <Button> {
                width: 80,
                height: 30,
                text: "Add Tag"
                draw_bg: {
                    color: #x4ECDC4
                }
                draw_text: {
                    color: #FFFFFF
                    text_style: {
                        font_size: 12.0
                    }
                }
            }
        }
        
        tag_dropdown = <View> {
            width: Fill,
            height: Fit,
            flow: Down,
            spacing: 5,
            visible: false,

            <Label> {
                width: Fill,
                height: Fit,
                text: "Select Tag:"
                draw_text: {
                    color: #666666
                    text_style: {
                        font_size: 12.0
                    }
                }
            }
            
            <View> {
                width: Fill,
                height: Fit,
                flow: Down,
                spacing: 3,

                tag_button_1 = <Button> {
                    width: Fill,
                    height: 25,
                    text: "Tag 1"
                    draw_bg: { color: #45B7D1 }
                    draw_text: {
                        color: #FFFFFF
                        text_style: { font_size: 12.0 }
                    }
                }

                tag_button_2 = <Button> {
                    width: Fill,
                    height: 25,
                    text: "Tag 2"
                    draw_bg: { color: #45B7D1 }
                    draw_text: {
                        color: #FFFFFF
                        text_style: { font_size: 12.0 }
                    }
                }

                tag_button_3 = <Button> {
                    width: Fill,
                    height: 25,
                    text: "Tag 3"
                    draw_bg: { color: #45B7D1 }
                    draw_text: {
                        color: #FFFFFF
                        text_style: { font_size: 12.0 }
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
                                        text: "Add New Tag:"
                                        draw_text: {
                                            color: #666666
                                            text_style: { font_size: 12.0 }
                                        }
                                    }
                    
                                    new_tag_button = <Button> {
                                        width: 60,
                                        height: 25,
                                        text: "Add"
                                        draw_bg: { color: #45B7D1 }
                                        draw_text: {
                                            color: #FFFFFF
                                            text_style: { font_size: 12.0 }
                                        }
                                    }                }

                new_tag_input_container = <View> {
                    width: Fill,
                    height: Fit,
                    visible: false,

                    new_tag_input = <TextInput> {
                        width: Fill,
                        height: 30,
                        text: "",
                        draw_text: {
                            color: #333333
                            text_style: { font_size: 12.0 }
                        }
                        draw_bg: { color: #F8F9FA }
                        draw_cursor: { color: #333333 }
                    }
                }
            }
        }
    }
}
