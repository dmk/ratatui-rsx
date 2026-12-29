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
fn expands_shorthand_like_explicit_attributes() {
    let compact = expand(
        r##"frame, area,
        <Column gap=1>
            <Panel height=1u16 bordered visible=false caption=r#"Jobs"# {r#type} />
            <Paragraph height=1 text="Ready" />
            <List fill=1 {items} {state} highlight_symbol="> " />
        </Column>"##,
    );
    let explicit = expand(
        r##"frame, area,
        <Column gap={1}>
            <Panel height={1u16} bordered={true} visible={false} caption={r#"Jobs"#} r#type={r#type} />
            <Paragraph height={1} text={"Ready"} />
            <List fill={1} items={items} state={state} highlight_symbol={"> "} />
        </Column>"##,
    );
    assert!(compact.status.success(), "{compact:?}");
    assert!(explicit.status.success(), "{explicit:?}");
    assert_eq!(compact.stdout, explicit.stdout);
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

#[test]
fn expands_the_macro_fixture_from_stdin_and_a_file() {
    let fixture = include_str!("../../../tests/fixtures/jobs.rs");
    let input = fixture
        .strip_prefix("view! {")
        .unwrap()
        .trim_end()
        .strip_suffix('}')
        .unwrap();
    let stdin = expand(input);
    assert!(stdin.status.success(), "{stdin:?}");
    syn::parse_str::<syn::Block>(std::str::from_utf8(&stdin.stdout).unwrap()).unwrap();

    let path = std::path::Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("ratatui-rsx-expand-{}.rsx", std::process::id()));
    std::fs::write(&path, input).unwrap();
    let file = Command::new(env!("CARGO_BIN_EXE_ratatui-rsx"))
        .arg("expand")
        .arg(&path)
        .output();
    std::fs::remove_file(&path).unwrap();
    let file = file.unwrap();
    assert!(file.status.success(), "{file:?}");
    assert_eq!(file.stdout, stdin.stdout);
}

#[test]
fn reports_malformed_syntax_at_the_offending_token() {
    let cases = [
        (
            "<Row>\n  <Panel width={1} width={2} />\n</Row>",
            3,
            20,
            "duplicate attribute",
        ),
        (
            "<Row>\n  <Panel fill={1} width={2} />\n</Row>",
            3,
            19,
            "use only one size",
        ),
        (
            "<Panel text={one two} />",
            2,
            18,
            "expected a single Rust expression",
        ),
        (
            "<Panel text={one />",
            2,
            13,
            "cannot parse string into token stream",
        ),
        (
            "<Column>\n  <Panel height={1} />",
            2,
            2,
            "expected </Column>",
        ),
        (
            "<Row>\n  {for (x, y) in pairs { <Panel width={1} /> }}\n</Row>",
            3,
            8,
            "expected a binding name",
        ),
        (
            "<Row>\n  {for x in xs { <Panel width={1} /><Panel /> }}\n</Row>",
            3,
            37,
            "expected one tag",
        ),
        (
            "<Row>\n  {if visible { <Panel /> }}\n</Row>",
            3,
            18,
            "expected width",
        ),
    ];
    for (view, line, column, message) in cases {
        let output = expand(&format!("frame, area,\n{view}"));
        let stderr = String::from_utf8(output.stderr).unwrap();
        assert!(!output.status.success(), "{view}");
        assert!(
            stderr.starts_with(&format!("<stdin>:{line}:{column}: ")),
            "{view}: {stderr}"
        );
        assert!(stderr.contains(message), "{view}: {stderr}");
    }
}

#[test]
fn reports_invalid_shorthand_at_the_offending_token() {
    let cases = [
        ("<List {state} state={other} />", 15, "duplicate attribute"),
        ("<List state={other} {state} />", 22, "duplicate attribute"),
        ("<Panel active active />", 15, "duplicate attribute"),
        (
            "<Panel {data.field} />",
            13,
            "expected one binding name in attribute shorthand",
        ),
        (
            "<Panel count=value />",
            14,
            "expected a literal or a braced Rust expression",
        ),
        ("<Paragraph>{text}</Paragraph>", 11, "expected `/`"),
    ];
    for (view, column, message) in cases {
        let output = expand(&format!("frame, area,\n{view}"));
        let stderr = String::from_utf8(output.stderr).unwrap();
        assert!(!output.status.success(), "{view}");
        assert_eq!(stderr, format!("<stdin>:2:{column}: {message}\n"), "{view}");
    }
}
