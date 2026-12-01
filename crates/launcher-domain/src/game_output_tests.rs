use super::*;

/// Feeds every line and the end of the output, returning what the user would read.
fn decode(lines: &[&str]) -> Vec<String> {
    let mut decoder = Log4jXmlDecoder::new();
    let mut readable: Vec<String> = lines.iter().flat_map(|line| decoder.push(line)).collect();
    readable.extend(decoder.finish());
    readable
}

// Taken from a real run of Minecraft 1.7.10 (the client writes one event per three lines, the
// event indented by two spaces and its message by four).
const REAL_1_7_10: &[&str] = &[
    r#"  <log4j:Event logger="bao" timestamp="1796126984021" level="INFO" thread="main">"#,
    "    <log4j:Message><![CDATA[Setting user: Dev]]></log4j:Message>",
    "  </log4j:Event>",
    r#"  <log4j:Event logger="bao" timestamp="1796126984331" level="INFO" thread="Client thread">"#,
    "    <log4j:Message><![CDATA[LWJGL Version: 2.9.1]]></log4j:Message>",
    "  </log4j:Event>",
    "",
    "Starting up SoundSystem...",
    "Initializing LWJGL OpenAL",
    "    (The LWJGL binding of OpenAL.  For more information, see http://www.lwjgl.org)",
    "OpenAL initialized.",
    "",
    r#"  <log4j:Event logger="btj" timestamp="1796126985377" level="INFO" thread="Sound Library Loader">"#,
    "    <log4j:Message><![CDATA[Sound engine started]]></log4j:Message>",
    "  </log4j:Event>",
];

#[test]
fn turns_real_1_7_10_events_into_a_level_and_a_message() {
    assert_eq!(
        decode(REAL_1_7_10),
        [
            "[INFO] Setting user: Dev",
            "[INFO] LWJGL Version: 2.9.1",
            "",
            "Starting up SoundSystem...",
            "Initializing LWJGL OpenAL",
            "    (The LWJGL binding of OpenAL.  For more information, see http://www.lwjgl.org)",
            "OpenAL initialized.",
            "",
            "[INFO] Sound engine started",
        ]
    );
}

#[test]
fn passes_lines_that_are_not_events_through_unchanged() {
    assert_eq!(
        decode(&["plain", "  indented <b>markup</b>", "<log4j:Other/>"]),
        ["plain", "  indented <b>markup</b>", "<log4j:Other/>"]
    );
}

#[test]
fn keeps_the_level_of_each_event() {
    let lines = [
        r#"<log4j:Event logger="x" timestamp="1" level="WARN" thread="t">"#,
        "<log4j:Message><![CDATA[careful]]></log4j:Message>",
        "</log4j:Event>",
        r#"<log4j:Event logger="x" timestamp="2" level="ERROR" thread="t">"#,
        "<log4j:Message><![CDATA[broken]]></log4j:Message>",
        "</log4j:Event>",
    ];
    assert_eq!(decode(&lines), ["[WARN] careful", "[ERROR] broken"]);
}

#[test]
fn splits_a_message_that_spans_several_lines() {
    let lines = [
        r#"<log4j:Event logger="x" timestamp="1" level="INFO" thread="t">"#,
        "<log4j:Message><![CDATA[first",
        "second",
        "",
        "fourth]]></log4j:Message>",
        "</log4j:Event>",
    ];
    assert_eq!(decode(&lines), ["[INFO] first", "second", "", "fourth"]);
}

#[test]
fn appends_the_stack_trace_after_the_message() {
    // The Throwable element is the one log4j writes for an event that carries an exception.
    let lines = [
        r#"<log4j:Event logger="x" timestamp="1" level="ERROR" thread="t">"#,
        "<log4j:Message><![CDATA[Couldn't save]]></log4j:Message>",
        "<log4j:Throwable><![CDATA[java.io.IOException: disk full",
        "\tat a.B.c(B.java:10)",
        "]]></log4j:Throwable>",
        "</log4j:Event>",
    ];
    assert_eq!(
        decode(&lines),
        [
            "[ERROR] Couldn't save",
            "java.io.IOException: disk full",
            "\tat a.B.c(B.java:10)",
        ]
    );
}

#[test]
fn does_not_end_the_event_at_a_closing_tag_written_inside_the_message() {
    let lines = [
        r#"<log4j:Event logger="x" timestamp="1" level="INFO" thread="t">"#,
        "<log4j:Message><![CDATA[<chat> </log4j:Event> still the message]]></log4j:Message>",
        "</log4j:Event>",
        "after",
    ];
    assert_eq!(
        decode(&lines),
        ["[INFO] <chat> </log4j:Event> still the message", "after"]
    );
}

#[test]
fn joins_the_cdata_sections_log4j_uses_to_write_a_closing_bracket_pair() {
    // `]]>` inside a message is written as `]]]]><![CDATA[>`.
    let lines = [
        r#"<log4j:Event logger="x" timestamp="1" level="INFO" thread="t">"#,
        "<log4j:Message><![CDATA[a]]]]><![CDATA[>b]]></log4j:Message>",
        "</log4j:Event>",
    ];
    assert_eq!(decode(&lines), ["[INFO] a]]>b"]);
}

#[test]
fn reads_a_message_written_as_escaped_text_instead_of_cdata() {
    let lines = [
        r#"<log4j:Event logger="x" timestamp="1" level="INFO" thread="t">"#,
        "<log4j:Message>a &lt; b &amp;&amp; c &gt; d &quot;e&quot; &apos;f&apos;</log4j:Message>",
        "</log4j:Event>",
    ];
    assert_eq!(decode(&lines), [r#"[INFO] a < b && c > d "e" 'f'"#]);
}

#[test]
fn leaves_out_a_level_that_is_missing_or_not_a_word() {
    let lines = [
        r#"<log4j:Event logger="x" timestamp="1" thread="t">"#,
        "<log4j:Message><![CDATA[no level]]></log4j:Message>",
        "</log4j:Event>",
        r#"<log4j:Event logger="x" timestamp="1" level="IN FO!" thread="t">"#,
        "<log4j:Message><![CDATA[odd level]]></log4j:Message>",
        "</log4j:Event>",
    ];
    assert_eq!(decode(&lines), ["no level", "odd level"]);
}

#[test]
fn shows_an_unfinished_event_as_it_arrived_when_the_game_ends() {
    let lines = [
        r#"  <log4j:Event logger="x" timestamp="1" level="INFO" thread="t">"#,
        "    <log4j:Message><![CDATA[cut off",
    ];
    assert_eq!(decode(&lines), lines);
}

#[test]
fn gives_an_event_back_as_it_arrived_when_it_grows_past_the_limit() {
    let mut decoder = Log4jXmlDecoder::new();
    let start = r#"<log4j:Event logger="x" timestamp="1" level="INFO" thread="t">"#;
    let filler = "x".repeat(MAX_EVENT_BYTES / 4);

    let mut shown = decoder.push(start);
    for _ in 0..8 {
        shown.extend(decoder.push(&filler));
    }

    assert!(shown.len() >= 2, "{}", shown.len());
    assert_eq!(shown[0], start);
    assert_eq!(decoder.finish().len(), 0);
}

#[test]
fn forgets_an_event_once_it_was_finished() {
    let mut decoder = Log4jXmlDecoder::new();
    decoder.push(r#"<log4j:Event logger="x" timestamp="1" level="INFO" thread="t">"#);
    assert_eq!(decoder.finish().len(), 1);
    assert_eq!(decoder.finish().len(), 0);
    assert_eq!(decoder.push("next"), ["next"]);
}
