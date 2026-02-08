use makepad_widgets::*;

live_design! {
    use link::theme::*;
    use link::widgets::*;
    
    pub ActiveSection = <View> {
        width: Fill,
        height: Fit,
        flow: Down,
        spacing: 5,

        <Label> {
            width: Fill,
            height: Fit,
            text: "Activity"
            draw_text: {
                color: #666666
                text_style: { font_size: 14.0 }
            }
        }

        <View> {
            width: Fill,
            height: Fit,
            flow: Right,
            spacing: 10,
            align: {y: 0.5}

            card_active = <Label> {
                width: Fill,
                height: Fit,
                text: "No activity records"
                draw_text: {
                    color: #333333
                    text_style: { font_size: 14.0 }
                }
            }

            add_active_button = <Button> {
                width: 80,
                height: 30,
                text: "Add Activity"
                draw_bg: { color: #45B7D1 }
                draw_text: {
                    color: #FFFFFF
                    text_style: { font_size: 12.0 }
                }
            }
        }
        
        active_dropdown = <View> {
            width: Fill,
            height: Fit,
            flow: Down,
            spacing: 5,
            visible: false,

            <Label> {
                width: Fill,
                height: Fit,
                text: "Activity Management:"
                draw_text: {
                    color: #666666
                    text_style: { font_size: 12.0 }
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
                        text: "Add New Activity:"
                        draw_text: {
                            color: #666666
                            text_style: { font_size: 12.0 }
                        }
                    }

                    new_active_button = <Button> {
                        width: 60,
                        height: 25,
                        text: "Add"
                        draw_bg: { color: #45B7D1 }
                        draw_text: {
                            color: #FFFFFF
                            text_style: { font_size: 12.0 }
                        }
                    }
                }

                new_active_input_container = <View> {
                    width: Fill,
                    height: Fit,
                    visible: false,

                    new_active_input = <TextInput> {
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
