use std::path::Path;

use crate::e2e::executable;

#[test]
fn the_executable_is_the_one_cargo_names() {
    let messages = r#"
{"reason":"compiler-artifact","target":{"name":"build-script-build"},"executable":null}
{"reason":"compiler-artifact","target":{"name":"other"},"executable":"target/debug/other"}
{"reason":"compiler-artifact","target":{"name":"app"},"executable":null}
{"reason":"compiler-artifact","target":{"name":"app"},"executable":"elsewhere/debug/app"}
{"reason":"build-finished","success":true}
"#;
    let found = executable(messages, "app");
    assert_eq!(found.as_deref(), Some(Path::new("elsewhere/debug/app")));
    assert_eq!(executable(messages, "missing"), None);
}
