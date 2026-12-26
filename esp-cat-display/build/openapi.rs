use std::{fs, path::Path};

struct Endpoint {
    method: &'static str,
    path: &'static str,
    docstring: &'static str,
    example: &'static str,
    status: u16,
}

const ENDPOINTS: &[Endpoint] = &[
    Endpoint {
        method: "get",
        path: "/ota",
        status: 200,
        docstring: "Read firmware status\nReturns version, ready, confirmed and key_id. An empty key_id indicates that OTA was not provisioned. The panel must receive and render HA state before installation.",
        example: "",
    },
    Endpoint {
        method: "post",
        path: "/ota",
        status: 200,
        docstring: "Install signed firmware\nSend one encrypted ESPCAT01 package with an explicit Content-Length. A successful response means staged for restart. Resume state updates and check GET /ota for the new version and confirmed=true.",
        example: "",
    },
    Endpoint {
        method: "post",
        path: "/v2/state",
        status: 200,
        docstring: "Submit an animation state\nSend the compiled pipe-delimited text below, up to 1024 bytes. Use /v2/caps for supported tokens. With bubble_hex_v1 use bubblehex: instead of bubble: to hex-encode each of the three UTF-8 text fields separately. Use - for empty. Example bubblehex:speech,pixel,-,48692c205061756c21,-,-. Fields in order: v2, emotion, action, intensity, duration_ms, speed_pct, look, face, tracks, bubble, effects, transition, priority, cooldown_ms. A dash omits a group. HA compiles JSON into this format. Check accepted, played and reason in the response. Meeting mode takes priority.",
        example: "v2|happy|dance|50|0|100|look:none,none,none,orange,normal,classic|face:open,neutral,pointed,center,neutral|-|-|-|transition:none,none,1|100|0",
    },
    Endpoint {
        method: "get",
        path: "/v2/caps",
        status: 200,
        docstring: "Discover animation capabilities\nRead the firmware registry, allowed actions, vocabulary, wire version and limits before composing an animation.",
        example: "",
    },
    Endpoint {
        method: "post",
        path: "/v2/react/{animation}/{intensity}/{duration_ms}/{speed_pct}/{text}",
        status: 200,
        docstring: "Play a simple reaction\nIntensity 0–100, speed 25–200 percent. Use 0 for default duration and a dash for no text. Returns a playback acknowledgement.",
        example: "dance/80/0/100/-",
    },
    Endpoint {
        method: "post",
        path: "/v2/notify",
        status: 200,
        docstring: "Synchronize the HA inbox\nUse esp_cat.present in HA for paginated messages. With notice_pages_v1 send id|count|milliseconds|pFLAGS:PAGE:TOTAL:TITLEMASK:SECONDARYMASK|LF-separated lines and handle next/prev. Use the esp_cat.notify action in HA for new messages. This internal protocol accepts ? for status, 0 to clear or id|count|milliseconds|ack|message. Use a unique positive u32 id, count 1–4, 1–86400000 ms, ack 0 or 1 and up to 150 supported characters. A pending badge uses id|count|0|0|. With notice_cache_v1 prefetch a neighbor using +id|milliseconds|pFLAGS:PAGE:TOTAL:TITLEMASK:SECONDARYMASK|text. Returns id, status, remaining_ms and page (one-based, zero if absent) plus cached (number of adjacent pages ready).",
        example: "?",
    },
    Endpoint {
        method: "get",
        path: "/logs",
        status: 200,
        docstring: "Read panel logs\nReturns OTLP JSON. Available to HA and the configured log client.",
        example: "",
    },
    Endpoint {
        method: "post",
        path: "/v2/visitor",
        status: 204,
        docstring: "Control the visitor stream\nSend the 64 lowercase hexadecimal characters of the HA stream token to start pulling video. Send an empty body to stop. Content-Length must be 64 to start or 0 to stop. No video upload.",
        example: "",
    },
    Endpoint {
        method: "post",
        path: "/v2/bell/quiet",
        status: 204,
        docstring: "Signal a doorbell silently\nShow a small bell beside the clock for 30 seconds. Empty body. Does not change the animation or start video.",
        example: "",
    },
    Endpoint {
        method: "post",
        path: "/v2/bell",
        status: 204,
        docstring: "Ring the doorbell\nShow the cat ringing a bell for ten seconds, with or without video. Empty body.",
        example: "",
    },
    Endpoint {
        method: "post",
        path: "/v2/watch",
        status: 204,
        docstring: "Signal visitor activity\nRequest a ten-second watch window with an empty body and Content-Length 0.",
        example: "",
    },
    Endpoint {
        method: "post",
        path: "/react/{emotion}/{action}/{intensity}/{duration_ms}/{hat}/{glasses}/{item}/{fur}/{build}/{tail}",
        status: 204,
        docstring: "Play a legacy reaction\nCompatibility endpoint. Acknowledges transport only. Prefer /v2/state for playback feedback.",
        example: "happy/wave/80/0/none/round/fish/cream/fluffy/short",
    },
    Endpoint {
        method: "post",
        path: "/{temperature}/{meeting}/{humidity}/{stamp}/{sun}/{download}/{upload}/{door}/{session}/{total}",
        status: 204,
        docstring: "Update dashboard sensors\nFor presentation_v3 use the HA service esp_cat.present (spec /api/esp_cat/v3/openapi.json on HA). Base HA heartbeat format. Local timestamp HHMMDDMMYYYY, meeting on or off, temperature in Celsius, humidity in percent and speeds in Mbit/s. Optional trailing fields: mood, signals, Unix seconds, bonus duration and widgets. With rooms_v1, prefix signals before ! or Z with @, phase 0-4 (morning, noon, afternoon, evening, night) and weather S clear, P partly cloudy, C cloudy, R rain, N snow, F fog, L lightning, W wind or T unknown. With weather_fx_v1, M means sleet, H hail, D downpour, B dry lightning, V overcast wind and E exceptional conditions. Optional ~1 advisory, ~2 severe or ~3 extreme follows the code before any flags (e.g. @2R~3). E uses a stylized storm scene. Optional .1, .2 or .3 after the weather and any warning sets pollen intensity, for example @2S.3. Example @4R for a rainy night. With mountains_v1 use @M instead of @ for Mountains. With layouts_v1 use @P for Mountain Retreat, @O for Pixel Office or @D for Smart Door Sign. Omit for Classic. With bubble_hex_v1 use ,Y1,48692c205061756c21, for hex UTF-8 (LF line breaks, 3 lines, 33 cells total, 16 per line, digit is emphasis bitmask). With text_widget_v1 insert ,X1,PAUL,_, after city/mountain weather for a temporary text widget. Replace on next dashboard update. With vacuum_v1, signal v indicates active vacuum cleaning. With office_presence_v1, signal i indicates confirmed office presence. With pet_needs_v1, append ~ and five hex digits to the bonus field for hunger, fatigue, happiness, curiosity and boredom (0 to F), e.g. b60~3a785. The optional X-Paul-Events response header reports cumulative touch, meal and nap counters.",
        example: "21.77/on/42.61/181923122026/below_horizon/34.3/unknown/disabled/231208590951/69",
    },
    #[cfg(feature = "debug-api")]
    Endpoint {
        method: "get",
        path: "/debug",
        status: 200,
        docstring: "Inspect runtime diagnostics\nDebug builds only. Available to HA and the configured log client.",
        example: "",
    },
];

fn operation(e: &Endpoint) -> String {
    let (summary, description) = e.docstring.split_once('\n').unwrap();
    let mut params = Vec::new();
    if e.path.contains('{') {
        let names = e
            .path
            .split('/')
            .filter_map(|s| s.strip_prefix('{')?.strip_suffix('}'));
        assert_eq!(names.clone().count(), e.example.split('/').count());
        for (name, value) in names.zip(e.example.split('/')) {
            params.push(format!(r#"{{"name":"{name}","in":"path","required":true,"schema":{{"type":"string"}},"example":"{value}"}}"#));
        }
    }
    let query = match e.path {
        "/logs" => Some(("level", r#""debug","info","warn","error""#)),
        "/debug" => Some((
            "section",
            r#""all","identity","runtime","display","reactions","network""#,
        )),
        _ => None,
    };
    if let Some((name, values)) = query {
        params.push(format!(
            r#"{{"name":"{name}","in":"query","schema":{{"type":"string","enum":[{values}]}}}}"#
        ));
    }
    let params = params.join(",");
    let body = match e.path {
        "/ota" if e.method=="post" => r#""requestBody":{"required":true,"content":{"application/octet-stream":{"schema":{"type":"string","format":"binary"}}}},"#.into(),
        "/v2/visitor" => {
            let token = r#"{"schema":{"type":"string","pattern":"^([0-9a-f]{64})?$","maxLength":64},"example":""}"#;
            format!(
                r#""requestBody":{{"required":false,"content":{{"application/octet-stream":{token},"text/plain":{token}}}}},"#
            )
        }
        "/v2/state" | "/v2/notify" => {
            let limit = if e.path == "/v2/state" { 1024 } else { 474 };
            format!(
                r#""requestBody":{{"required":true,"content":{{"text/plain":{{"schema":{{"type":"string","maxLength":{limit}}},"example":"{}"}}}}}},"#,
                e.example
            )
        }
        _ => String::new(),
    };
    let conflict = if e.method == "post" && e.path == "/ota" {
        r#","409":{"description":"Not ready or version is not newer."},"500":{"description":"Flash verification failed."}"#
    } else if e.method == "post" && e.status == 200 && e.path != "/v2/notify" {
        r#","409":{"description":"Animation rejected. Inspect reason for meeting, priority, limits or unsupported tokens."}"#
    } else {
        ""
    };
    let success = if e.status == 204 {
        r#"{"description":"No content"}"#
    } else {
        r#"{"description":"Success","content":{"application/json":{"schema":{"type":"object"}}}}"#
    };
    format!(
        r#""{}":{{"summary":"{summary}","description":"{description}","parameters":[{params}],{body}"responses":{{"{}":{success},"400":{{"description":"Malformed request"}},"403":{{"description":"Check client address and X-Panel-Key"}}{conflict}}}}}"#,
        e.method, e.status
    )
}

pub fn generate(dir: &Path) {
    let paths = ENDPOINTS
        .chunk_by(|a, b| a.path == b.path)
        .map(|group| {
            format!(
                r#""{}":{{{}}}"#,
                group[0].path,
                group.iter().map(operation).collect::<Vec<_>>().join(",")
            )
        })
        .collect::<Vec<_>>()
        .join(",");
    let version = env!("CARGO_PKG_VERSION");
    let spec = format!(
        r#"{{"openapi":"3.0.3","info":{{"title":"ESP Cat Panel","version":"{version}","description":"Read-only reference. Run API calls from the configured Home Assistant host with X-Panel-Key on a trusted network. HTTP is unencrypted. Never paste credentials into this page."}},"components":{{"securitySchemes":{{"PanelKey":{{"type":"apiKey","in":"header","name":"X-Panel-Key"}}}}}},"security":[{{"PanelKey":[]}}],"paths":{{{paths}}}}}"#
    );
    crate::json::parse(&spec).expect("invalid OpenAPI JSON");
    assert!(!spec.contains('<') && spec.len() < 16384);
    fs::write(dir.join("openapi.json"), &spec).unwrap();
    fs::write(dir.join("swagger.html"), PAGE.replace("$SPEC", &spec)).unwrap();
}

const PAGE: &str = r##"<!doctype html><html lang="en"><meta charset="utf-8">
<meta name="viewport" content="width=device-width,initial-scale=1"><meta name="referrer" content="no-referrer">
<title>ESP Cat · API</title><link rel="icon" href="data:,">
<style>body{margin:0;color:#242933;font:16px/1.5 system-ui}header{background:#20242c;color:white}header a{color:#ffd591;float:right}section,nav{max-width:1180px;margin:auto;padding:16px}pre{white-space:pre-wrap;overflow-wrap:anywhere;background:#f3f5f7;padding:14px}summary{cursor:pointer;overflow-wrap:anywhere;padding:10px 0}details{border-bottom:1px solid #ddd}.swagger-ui .auth-wrapper,.swagger-ui .authorization__btn{display:none!important}</style>
<header><nav><a href="/openapi.json">OpenAPI JSON</a><strong>ESP Cat</strong> &nbsp; / &nbsp; Panel API</nav></header>
<section><h2>Send a state from the Home Assistant host</h2>Set PANEL_KEY privately in your shell. Only use HTTP on a trusted network.<pre id="sample"></pre><div id="local"></div></section>
<div id="swagger"></div>
<script>
const spec=$SPEC;
const state=spec.paths["/v2/state"].post.requestBody.content["text/plain"].example;
document.getElementById("sample").textContent='curl -i -H "X-Panel-Key: $PANEL_KEY" -H "Content-Type: text/plain" --data-binary \''+state+'\' '+location.origin+'/v2/state';
const local=document.getElementById("local");
for(const [path,item] of Object.entries(spec.paths))for(const [method,op] of Object.entries(item)){
 const row=document.createElement("details");
 const title=document.createElement("summary");
 title.textContent=method.toUpperCase()+" "+path+" — "+op.summary;
 row.append(title,op.description);
 local.append(row);
}
function start(){
 if(!window.SwaggerUIBundle)return;
 SwaggerUIBundle({spec,dom_id:"#swagger",validatorUrl:null,supportedSubmitMethods:[],tryItOutEnabled:false,onComplete:()=>local.hidden=true});
}
</script>
<link rel="stylesheet" href="https://cdn.jsdelivr.net/npm/swagger-ui-dist@5.36.0/swagger-ui.css" crossorigin="anonymous" integrity="sha384-z/AtSaOHGn5MJ5auAHXUypohywlIWLBZo1jeGmhdpVIbCnFhxAH92cwdV41oyINc">
<script async src="https://cdn.jsdelivr.net/npm/swagger-ui-dist@5.36.0/swagger-ui-bundle.js" crossorigin="anonymous" integrity="sha384-fUpRgC19yPykTqzdrUbdAg8NTiu16NEKf9U12J+IJWCg8/1mEI8f2+PEIz60Wyd+" onload="start()"></script></html>"##;
