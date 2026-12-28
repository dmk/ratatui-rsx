view! { frame, area,
    <Column gap={1}>
        {if show_filter {
            <Paragraph height={1} text={query} />
        }}
        {for job in jobs {
            <Row height={job.height} gap={1}>
                <Paragraph width={12} text={job.label} />
                <Widget fill={1} value={Gauge::default().percent(job.percent)} />
            </Row>
        }}
        <Paragraph height={1} text={summary} />
    </Column>
}
