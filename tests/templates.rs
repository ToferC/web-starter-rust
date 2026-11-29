use web_starter::load_templates;

#[test]
fn all_templates_load() {
    if let Err(e) = load_templates() {
        panic!("{e:#}");
    }
}
