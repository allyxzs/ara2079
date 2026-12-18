
use std::io::{Read,Write};
use std::net::TcpListener;
use ara2079::{grafico,nucleo,web};
fn main(){
 let args:Vec<String>=std::env::args().skip(1).collect();
 match args.first().map(|s|s.as_str()){
  Some("--version")|Some("version")=>println!("ara2079 1.0.0"),
  Some("demo")=>println!("{}",nucleo::demo_json()),
  Some("assess")=>{
   let path=args.get(1).unwrap_or_else(||{eprintln!("usage: ara2079 assess exemplo/caso.json");std::process::exit(2)});
   let txt=std::fs::read_to_string(path).unwrap_or_else(|e|{eprintln!("{}",e);std::process::exit(2)});
   match nucleo::parse(&txt).and_then(|c|nucleo::assess(&c).map(|r|(c,r))){
    Ok((c,r))=>println!("{}",nucleo::resultado_json(&c,&r)),
    Err(e)=>{eprintln!("{}",e);std::process::exit(2)}}}
  Some("grafico")=>{
   let out=args.get(1).map(|s|s.as_str()).unwrap_or("assets/grafico.svg");
   std::fs::write(out,grafico::grafico_svg()).expect("write grafico");}
  Some("serve")=>serve(),
  _=>{println!("ARA 2079 Space Elevator Feasibility Lab\nusage: demo | assess <caso.json> | grafico [path] | serve | --version");
      if !args.is_empty(){std::process::exit(2)}}}
}
fn serve(){
 let port=20790; let listener=TcpListener::bind(("127.0.0.1",port)).expect("bind 127.0.0.1");
 println!("ARA 2079 at http://127.0.0.1:{}",port);
 for stream in listener.incoming(){ if let Ok(mut s)=stream{ std::thread::spawn(move||handle(&mut s)); } }
}
fn handle(s:&mut std::net::TcpStream){
 let mut buf=[0u8;16384]; let n=s.read(&mut buf).unwrap_or(0);
 let req=String::from_utf8_lossy(&buf[..n]).to_string();
 let (code,ctype,body)=if req.starts_with("GET / ")||req.starts_with("GET / HTTP"){
   (200,"text/html; charset=utf-8",web::pagina())}
  else if req.starts_with("GET /api/health"){(200,"application/json",r#"{"ok":true,"agente":"ara2079","porta":20790}"#.into())}
  else if req.starts_with("GET /api/demo"){(200,"application/json",nucleo::demo_json())}
  else if req.starts_with("POST /api/assess"){
   let body=req.split("\r\n\r\n").nth(1).unwrap_or("");
   match nucleo::parse(body).and_then(|c|nucleo::assess(&c).map(|r|(c,r))){
    Ok((c,r))=>(200,"application/json",nucleo::resultado_json(&c,&r)),
    Err(e)=>(400,"application/json",format!(r#"{{"error":"{}"}}"#,e))}}
  else{(404,"application/json",r#"{"error":"not found"}"#.into())};
 let resp=format!("HTTP/1.1 {} OK\r\ncontent-type: {}\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{}",code,ctype,body.len(),body);
 let _=s.write_all(resp.as_bytes());
}
