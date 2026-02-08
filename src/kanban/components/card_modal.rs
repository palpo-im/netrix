use makepad_widgets::*;

live_design! {
    use link::theme::*;
    use link::widgets::*;
    use crate::components::modal_header::ModalHeader;
    use crate::components::card_info_section::CardInfoSection;
    use crate::components::tag_section::TagSection;
    use crate::components::todo_section::TodoSection;
    use crate::components::active_section::ActiveSection;
    
    pub CardDetailModal = <Modal> {
        content: <RoundedView> {
            width: 800,
            height: 600,
            padding: 20,
            flow: Down,
            spacing: 15,
            draw_bg: {
                color: #FFFFFF
            }
            
            <ModalHeader> {}
            
            <View> {
                width: Fill,
                height: Fill,
                flow: Right,
                spacing: 20,
                
                <ScrollYView> {
                    width: Fit,
                    height: Fill,
                    scroll_bars: <ScrollBars> {
                        show_scroll_y: true
                    }

                    <View> {
                        width: 450,
                        height: Fit,
                        flow: Down,
                        spacing: 15,
                        
                        <CardInfoSection> {}
                        
                        <TagSection> {}
                        
                        <TodoSection> {}
                    }
                }
                
                <ScrollYView> {
                    width: Fill,
                    height: Fill,
                    scroll_bars: <ScrollBars> {
                        show_scroll_y: true
                    }

                    <View> {
                        width: Fill,
                        height: Fit,
                        flow: Down,
                        spacing: 15,
                        
                        <ActiveSection> {}
                    }
                }
            }
        }
    }
}
