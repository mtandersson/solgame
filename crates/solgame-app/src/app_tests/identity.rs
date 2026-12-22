use super::*;

#[test]
fn the_window_identifies_itself_as_solgame_everywhere_it_can() {
    let conf = settings();
    assert_eq!(conf.window_title, "Solgame");
    assert_eq!(conf.platform.linux_wm_class, "Solgame");
}
