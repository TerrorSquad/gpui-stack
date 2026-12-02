use gpui_stack_app::actions::ACTIONS;
use gpui_stack_app::palette::{NOT_LISTED, rank};

#[test]
fn ranks_label_starts_first_and_hides_the_palette_itself() {
    let all: Vec<_> = ACTIONS.iter().collect();
    let ids = |q: &str| rank(&all, q).iter().map(|d| d.id).collect::<Vec<_>>();
    assert_eq!(ids("new").first(), Some(&"notes.new"));
    assert_eq!(ids("zoom"), ["app.zoom_in", "app.zoom_out", "app.zoom_reset"]);
    assert!(ids("").iter().all(|id| !NOT_LISTED.contains(id)));
    assert!(ids("xyzzy").is_empty());
}
