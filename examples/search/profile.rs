use ratatui_rsx::component;

#[component]
pub(super) fn profile(login: &str, bio: &str) {
    let heading = format!("@{login}");
    view! {
        <Column>
            <Paragraph height={1} text={heading} />
            <Paragraph fill={1} text={bio} />
        </Column>
    }
}
