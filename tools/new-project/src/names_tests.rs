use crate::Names;

fn refused(slug: &str, display: &str, identifier: Option<&str>) -> String {
    match Names::new(slug, display, identifier) {
        Ok(names) => panic!("accepted {names:?}"),
        Err(error) => error.to_string(),
    }
}

#[test]
fn the_folder_name_must_work_as_a_package_a_crate_and_a_log_folder() {
    for slug in ["demo-app", "demo", "demo2", "demo-2"] {
        assert_eq!(Names::new(slug, "Demo", None).unwrap().slug(), slug);
    }
    for slug in [
        "", "Demo", "my_app", "-x", "x-", "a--b", "2048", "a b", "a.b", "小鎮",
    ] {
        assert!(refused(slug, "Demo", None).contains("小寫"), "{slug}");
    }
}

#[test]
fn the_identifier_is_the_folder_name_without_dashes_unless_given() {
    let identifier = |given| {
        let names = Names::new("demo-app", "Demo App", given).unwrap();
        names.identifier().to_owned()
    };
    assert_eq!(identifier(None), "dev.zuexx.demoapp");
    assert_eq!(identifier(Some("com.example.demo")), "com.example.demo");
}

#[test]
fn the_identifier_must_work_as_a_folder_name() {
    for identifier in [
        "", "demo", "com.", ".com", "com..x", "com.a b", "com/a", "com.小",
    ] {
        assert!(
            refused("demo", "Demo", Some(identifier)).contains("identifier"),
            "{identifier}"
        );
    }
}

#[test]
fn the_display_name_must_fit_in_rust_and_json_strings_unescaped() {
    for display in [
        "Demo App",
        "小鎮",
        "Zoë's {demo} & more",
        "👩\u{200d}🚀 ❤\u{fe0f}",
    ] {
        assert_eq!(
            Names::new("demo", display, None).unwrap().display(),
            display
        );
    }
    for display in ["", "  ", " Demo", "Demo ", "a\"b", "a\\b", "a\nb"] {
        assert!(
            refused("demo", display, None).contains("顯示名稱"),
            "{display:?}"
        );
    }
}

#[test]
fn the_display_name_has_no_character_that_cannot_be_seen() {
    for hidden in [
        '\u{ad}', '\u{61c}', '\u{200b}', '\u{200e}', '\u{200f}', '\u{2028}', '\u{202a}',
        '\u{202e}', '\u{2060}', '\u{2066}', '\u{2069}', '\u{feff}',
    ] {
        let display = format!("A{hidden}B");
        assert!(
            refused("demo", &display, None).contains("看不見"),
            "{display:?}"
        );
    }
}

#[test]
fn a_new_name_that_contains_an_old_one_is_not_replaced_again() {
    let names = Names::new(
        "my-gpui-template",
        "GPUI Template gpui-template",
        Some("com.example.gpui-template-demo"),
    )
    .unwrap();
    assert_eq!(
        names.rename("dev.zuexx.gpuitemplate|GPUI Template|gpui-template|gpui_template.pdb"),
        "com.example.gpui-template-demo|GPUI Template gpui-template|my-gpui-template|\
         my_gpui_template.pdb"
    );
}

#[test]
fn every_name_of_the_template_is_replaced() {
    let names = Names::new("demo-app", "Demo App", Some("com.example.demo")).unwrap();
    let renamed = names.rename(
        "dev.zuexx.gpuitemplate/logs gpui_template_core::tr gpui_template.pdb \
         GPUI Template Light gpui-template-core gpui-template-2",
    );
    assert_eq!(
        renamed,
        "com.example.demo/logs demo_app_core::tr demo_app.pdb \
         Demo App Light demo-app-core demo-app-2"
    );
}

#[test]
fn the_names_of_gpui_and_gpui_kit_stay() {
    let names = Names::new("demo-app", "Demo App", None).unwrap();
    let text = "gpui-kit gpui_kit::open_window gpui::App gpui_component GPUI 0.3.0 zuexx 你好";
    assert_eq!(names.rename(text), text);
}
