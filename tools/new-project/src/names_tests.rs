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
    for display in ["Demo App", "小鎮", "Zoë's {demo} & more"] {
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
