
pub fn num(s:&str,key:&str)->Option<f64>{
 let pat=format!("\"{}\"",key); let i=s.find(&pat)?; let rest=&s[i+pat.len()..];
 let rest=rest.trim_start().strip_prefix(':')?.trim_start();
 let end=rest.find(|c:char| !(c.is_ascii_digit()||c=='.'||c=='-'||c=='e'||c=='E'||c=='+')).unwrap_or(rest.len());
 rest[..end].parse().ok()
}
pub fn string(s:&str,key:&str)->Option<String>{
 let pat=format!("\"{}\"",key); let i=s.find(&pat)?; let rest=&s[i+pat.len()..];
 let rest=rest.trim_start().strip_prefix(':')?.trim_start().strip_prefix('"')?;
 let end=rest.find('"')?; Some(rest[..end].to_string())
}
pub fn esc(s:&str)->String{ s.replace('\\',"\\\\").replace('"',"\\\"") }
