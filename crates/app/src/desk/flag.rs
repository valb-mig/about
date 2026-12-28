use about_infra::os;
use gpui_kit::*;
use uuid::Uuid;

use super::Desk;

impl Desk {
    pub fn fly(&mut self, again: bool, window: &Window, cx: &App) {
        let flag = self.fleet.read(cx).flag();
        if again || flag != self.flag {
            self.flag = flag;
            os::flag(window, flag);
        }
    }

    pub fn turned(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if window.is_window_active() {
            let me = cx.entity_id();
            self.fleet.update(cx, |fleet, cx| fleet.greet(me, cx));
        }
        self.fly(true, window, cx);
    }

    pub fn knock(&self, session: Uuid, window: &Window, cx: &Context<Self>) {
        if cfg!(windows) && self.fleet.read(cx).owns(cx.entity_id(), session) {
            window.request_attention();
        }
    }
}
