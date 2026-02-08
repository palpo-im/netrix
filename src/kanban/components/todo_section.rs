use makepad_widgets::*;

live_design! {
    use link::theme::*;
    use link::widgets::*;
 
    pub TodoSection = <View> {
        width: Fill,
        height: Fit,
        flow: Down,
        spacing: 5,

        <Label> {
            width: Fill,
            height: Fit,
            text: "Todos"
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

            card_todos = <Label> {
                width: Fill,
                height: Fit,
                text: "No todos"
                draw_text: {
                    color: #333333
                    text_style: { font_size: 14.0 }
                }
            }

            add_todo_button = <Button> {
                width: 80,
                height: 30,
                text: "Add Todo"
                draw_bg: { color: #45B7D1 }
                draw_text: {
                    color: #FFFFFF
                    text_style: { font_size: 12.0 }
                }
            }
        }

      
        todo_dropdown = <View> {
            width: Fill,
            height: Fit,
            flow: Down,
            spacing: 5,
            visible: false,

                    <Label> {
                        width: Fill,
                        height: Fit,
                        text: "Todo Management:"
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
                                text: "Add New Todo:"
                                draw_text: {
                                    color: #666666
                                    text_style: { font_size: 12.0 }
                                }
                            }
            
                            new_todo_button = <Button> {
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
                new_todo_input_container = <View> {
                    width: Fill,
                    height: Fit,
                    visible: false,

                    new_todo_input = <TextInput> {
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
