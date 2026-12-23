//! The adapter over real HTTP with the protocol library's own client.
use super::*;
use rmcp::{
    ServiceExt,
    model::CallToolRequestParams,
    transport::{
        StreamableHttpClientTransport, streamable_http_client::StreamableHttpClientTransportConfig,
    },
};
use std::sync::Mutex;

#[derive(Clone, Default)]
struct Shop(Arc<Mutex<Vec<String>>>);

#[derive(Clone)]
struct Person(&'static str);

fn tool(name: &str, effect: Effect) -> (Tool, String) {
    let schema = |value: Value| value.as_object().cloned().unwrap();
    (
        Tool {
            name: name.into(),
            purpose: "Synthetic.".into(),
            input: schema(json!({"type": "object", "properties": {"size": {"type": "integer"}}})),
            output: Some(schema(json!({"type": "object"}))),
            permissions: vec!["shop.read".into(), format!("shop.{name}")],
            effect,
        },
        name.to_owned(),
    )
}

impl Tools for Shop {
    type Caller = Person;
    type Entry = String;

    fn may(&self, caller: &Person, permission: &str) -> bool {
        permission == "shop.read" || permission == "shop.stock" || caller.0 == "alice"
    }

    async fn list(&self, _caller: &Person) -> Result<Vec<(Tool, String)>, Refusal> {
        Ok(vec![
            tool("stock", Effect::Read),
            tool("order_draft", Effect::Propose),
            tool("prices", Effect::Read),
        ])
    }

    async fn call(
        &self,
        caller: &Person,
        _entry: String,
        arguments: Map<String, Value>,
    ) -> Result<Output, Refusal> {
        let size = match arguments.get("size") {
            Some(size) => size.as_u64().ok_or(Refusal::InvalidArguments)?,
            None => 1,
        };
        Ok(Output {
            data: json!({"for": caller.0, "text": "x".repeat(size as usize)}),
            truncated: false,
        })
    }

    fn called(&self, caller: &Person, call: Called<'_>) {
        self.0.lock().unwrap().push(format!(
            "{} {} {}",
            caller.0,
            call.tool.unwrap_or("-"),
            call.outcome
        ));
    }
}

async fn serve(shop: Shop, person: &'static str, hosts: &[&str]) -> String {
    let server = Server {
        name: "shop".into(),
        version: "1".into(),
        instructions: "A synthetic shop.".into(),
        hosts: hosts.iter().map(|host| (*host).to_owned()).collect(),
        max_result_bytes: 2000,
    };
    let router = axum::Router::new()
        .route_service("/mcp", service(shop, server))
        .layer(axum::Extension(Person(person)));
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let address = listener.local_addr().unwrap();
    tokio::spawn(async move { axum::serve(listener, router).await });
    format!("http://{address}/mcp")
}

fn call(name: &'static str, arguments: Value) -> CallToolRequestParams {
    CallToolRequestParams::new(name).with_arguments(arguments.as_object().cloned().unwrap())
}

#[tokio::test(flavor = "multi_thread")]
async fn a_client_sees_and_runs_the_callers_tools() {
    let shop = Shop::default();
    let url = serve(shop.clone(), "alice", &["127.0.0.1"]).await;
    let client = ()
        .serve(StreamableHttpClientTransport::from_config(
            StreamableHttpClientTransportConfig::with_uri(url),
        ))
        .await
        .unwrap();
    let tools = client.list_all_tools().await.unwrap();
    let names: Vec<&str> = tools.iter().map(|tool| tool.name.as_ref()).collect();
    assert_eq!(names, ["order_draft", "prices", "stock"]);
    // A program can ask before it prepares something and just read otherwise.
    let hints: Vec<_> = tools
        .iter()
        .map(|tool| {
            let hints = tool.annotations.as_ref().unwrap();
            (hints.read_only_hint, hints.destructive_hint)
        })
        .collect();
    let (proposal, read) = ((Some(false), Some(false)), (Some(true), None));
    assert_eq!(hints, [proposal, read, read]);

    let result = client.call_tool(call("stock", json!({}))).await.unwrap();
    let data = result.structured_content.unwrap();
    assert_eq!(data["notice"], NOTICE);
    assert_eq!(data["data"], json!({"for": "alice", "text": "x"}));

    let prepared = client.call_tool(call("order_draft", json!({}))).await;
    assert_ne!(prepared.unwrap().is_error, Some(true));
    assert!(client.call_tool(call("order", json!({}))).await.is_err());
    for (arguments, words) in [
        (json!({"size": "big"}), "input schema"),
        (json!({"size": 5000}), "too large"),
    ] {
        let refused = client.call_tool(call("stock", arguments)).await.unwrap();
        assert_eq!(refused.is_error, Some(true));
        assert!(refused.content[0].as_text().unwrap().text.contains(words));
    }
    assert_eq!(
        *shop.0.lock().unwrap(),
        [
            "alice stock ok",
            "alice order_draft ok",
            "alice - unknown_tool",
            "alice stock invalid_arguments",
            "alice stock too_large"
        ]
    );
    client.cancel().await.unwrap();
}

#[tokio::test(flavor = "multi_thread")]
async fn a_tool_without_its_permission_does_not_exist() {
    let url = serve(Shop::default(), "bob", &["127.0.0.1"]).await;
    let client = ()
        .serve(StreamableHttpClientTransport::from_config(
            StreamableHttpClientTransportConfig::with_uri(url),
        ))
        .await
        .unwrap();
    let tools = client.list_all_tools().await.unwrap();
    assert_eq!(tools.len(), 1);
    assert!(client.call_tool(call("prices", json!({}))).await.is_err());
    client.cancel().await.unwrap();
}

#[tokio::test(flavor = "multi_thread")]
async fn another_host_name_is_refused() {
    let url = serve(Shop::default(), "bob", &["nabs.example.test"]).await;
    let client = ()
        .serve(StreamableHttpClientTransport::from_config(
            StreamableHttpClientTransportConfig::with_uri(url),
        ))
        .await;
    assert!(client.is_err());
}
