use std::{
    io::Write,
    process::{Command, Output, Stdio},
};

fn expand(input: &str) -> Output {
    let mut child = Command::new(env!("CARGO_BIN_EXE_ratatui-rsx"))
        .arg("expand")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    child
        .stdin
        .take()
        .unwrap()
        .write_all(input.as_bytes())
        .unwrap();
    child.wait_with_output().unwrap()
}

#[test]
fn prints_the_shared_expansion_as_rust() {
    let input = "frame, area, <Profile login={selected} bio={bio} />";
    let output = expand(input);
    assert!(output.status.success(), "{output:?}");
    let formatted = String::from_utf8(output.stdout).unwrap();
    assert!(formatted.starts_with("{\n"));
    assert!(formatted.contains("ProfileProps {"));

    let macro_tokens = ratatui_rsx_codegen::expand(input.parse().unwrap()).unwrap();
    let macro_file = syn::parse_quote!(fn draw() #macro_tokens);
    assert_eq!(
        format!("fn draw() {formatted}"),
        prettyplease::unparse(&macro_file)
    );
}

#[test]
fn reports_a_view_error_at_its_source() {
    let output = expand("frame, area,\n<Paragraph />");
    assert!(!output.status.success());
    assert!(output.stdout.is_empty());
    assert_eq!(
        String::from_utf8(output.stderr).unwrap(),
        "<stdin>:2:2: Paragraph needs text={...}\n"
    );
}

#[test]
fn expands_conditional_layouts_and_points_to_the_unsized_branch() {
    let output = expand(
        "frame, area, <Row>{if wide { <Paragraph width={12} text={left} /> }} \
         <Paragraph fill={1} text={right} /></Row>",
    );
    assert!(output.status.success(), "{output:?}");
    let formatted = String::from_utf8(output.stdout).unwrap();
    assert!(formatted.contains("if wide"));
    assert!(formatted.contains(".split(area)"));

    let output = expand(
        "frame, area, <Row>{if wide { <Paragraph width={12} text={left} /> } else {\n\
         <Paragraph text={right} /> }}</Row>",
    );
    assert!(!output.status.success());
    assert_eq!(
        String::from_utf8(output.stderr).unwrap(),
        "<stdin>:2:2: expected width, min_width or fill\n"
    );
}

#[test]
fn expands_repeated_children_and_points_to_an_unsized_tag() {
    let input = "frame, area, <Column>{for job in jobs { \
        <Paragraph height={job.height} text={job.label} /> }}</Column>";
    let output = expand(input);
    assert!(output.status.success(), "{output:?}");
    let formatted = String::from_utf8(output.stdout).unwrap();
    assert!(formatted.contains("in jobs"));
    assert!(formatted.contains("Constraint::Length(job.height)"));
    assert!(formatted.contains(".split(area)"));

    let output = expand(
        "frame, area, <Column>{for job in jobs {\n<Paragraph text={job.label} /> }}</Column>",
    );
    assert!(!output.status.success());
    assert_eq!(
        String::from_utf8(output.stderr).unwrap(),
        "<stdin>:2:2: expected height, min_height or fill\n"
    );
}
