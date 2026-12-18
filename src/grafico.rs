
pub fn grafico_svg()->String{
 let mats=[("steel",0.13),("kevlar",2.5),("carbon fiber",3.5),("nanotube (theory)",60.0),("required x1.5 safety",79.6)];
 let mut rows=String::new();
 for (i,(k,v)) in mats.iter().enumerate(){
  let w=(v/80.0*500.0) as i64;
  rows.push_str(&format!("<text x=\"30\" y=\"{}\" fill=\"#e5e7eb\" font-family=\"sans-serif\" font-size=\"16\">{}</text><rect x=\"250\" y=\"{}\" width=\"{}\" height=\"26\" rx=\"8\" fill=\"#818cf8\"/><text x=\"{}\" y=\"{}\" fill=\"#a5b4fc\" font-family=\"sans-serif\" font-size=\"15\">{:.2}</text>\n",70+i*52,k,52+i*52,w.max(3),262+w,70+i*52,v));
 }
 format!("<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 900 340\"><rect width=\"900\" height=\"340\" fill=\"#0a0c14\"/><text x=\"30\" y=\"36\" fill=\"#818cf8\" font-family=\"sans-serif\" font-size=\"21\" font-weight=\"bold\">Specific strength, MJ/kg (MYuri scale) — the honest gap</text>\n{}</svg>\n",rows)
}
