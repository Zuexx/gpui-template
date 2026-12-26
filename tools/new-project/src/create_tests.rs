const OF_THE_TEMPLATE: &str = include_str!("../../../PLAN.md");
const OF_A_NEW_PROJECT: &str = include_str!("../blank/PLAN.md");

fn development_rules(plan: &str) -> Vec<&str> {
    plan.lines()
        .skip_while(|line| *line != "## 開發規則")
        .skip(1)
        .take_while(|line| !line.starts_with("## "))
        .filter(|line| !line.contains("`TEMPLATE.md`"))
        .collect()
}

#[test]
fn a_new_project_starts_with_the_development_rules_of_the_template() {
    let rules = development_rules(OF_THE_TEMPLATE);
    assert!(rules.len() > 5, "{rules:#?}");
    assert_eq!(development_rules(OF_A_NEW_PROJECT), rules);
}
