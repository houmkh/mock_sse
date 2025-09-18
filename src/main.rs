use hyper::service::{make_service_fn, service_fn};
use hyper::{Body, Method, Request, Response, Server, StatusCode};
use std::convert::Infallible;
use std::time::Duration;
use tokio::time;
use futures::stream::{self, Stream};
use serde_json::json;

async fn handle_request(req: Request<Body>) -> Result<Response<Body>, Infallible> {
    match (req.method(), req.uri().path()) {
        (&Method::GET, "/") => {
            // 返回一个简单的HTML页面用于测试
            let html = r#"
<!DOCTYPE html>
<html>
<head>
    <title>SSE Test</title>
</head>
<body>
    <h1>Server-Sent Events Test</h1>
    <div id="messages"></div>
    <script>
        const eventSource = new EventSource('/events');
        const messages = document.getElementById('messages');
        
        eventSource.onmessage = function(event) {
            const div = document.createElement('div');
            div.textContent = 'Data: ' + event.data;
            messages.appendChild(div);
        };
        
        eventSource.onerror = function(event) {
            console.error('SSE error:', event);
        };
    </script>
</body>
</html>
            "#;
            
            Ok(Response::builder()
                .status(StatusCode::OK)
                .header("content-type", "text/html")
                .header("x-accel-buffering", "no")
                .body(Body::from(html))
                .unwrap())
        }
        (&Method::GET, "/events") => {
            // SSE
            let stream = create_sse_stream();
            
            Ok(Response::builder()
                .status(StatusCode::OK)
                .header("content-type", "text/event-stream")
                .header("cache-control", "no-cache")
                .header("connection", "keep-alive")
                .header("access-control-allow-origin", "*")
                .header("x-accel-buffering", "no")
                .body(Body::wrap_stream(stream))
                .unwrap())
        }
        _ => {
            // 404 handler
            println!("Unhandled request: {} {}", req.method(), req.uri().path());
            Ok(Response::builder()
                .status(StatusCode::NOT_FOUND)
                .body(Body::from("Not Found"))
                .unwrap())
        }
    }
}

fn create_sse_stream() -> impl Stream<Item = Result<String, std::io::Error>> {
    println!("SSE connection established, starting to send events...");
    stream::unfold(0u32, |counter| async move {
        time::sleep(Duration::from_secs(2)).await;
        
        let data = json!({
            "timestamp": chrono::Utc::now().timestamp(),
            "counter": counter,
            "message": format!("Hello from server! Count: {}", counter)
        });
        
        let sse_data = format!("data: {}\n\n", data);
        Some((Ok(sse_data), counter + 1))
    })
}

#[tokio::main]
async fn main() {
    let addr = ([127, 0, 0, 1], 3000).into();
    
    let make_svc = make_service_fn(|_conn| async {
        Ok::<_, Infallible>(service_fn(handle_request))
    });
    
    let server = Server::bind(&addr).serve(make_svc);
    
    println!("SSE server started at http://{}", addr);
    println!("Visit http://localhost:3000 to view the test page");
    println!("SSE event stream endpoint: http://localhost:3000/events");
    
    if let Err(e) = server.await {
        eprintln!("Server error: {}", e);
    }
}
