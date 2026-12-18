
use crate::json;
#[derive(Debug,Clone)]
pub struct Caso{pub payload_kg:f64,pub climber_speed_kmh:f64,pub material_strength:f64,pub safety_factor:f64,pub material:String}
#[derive(Debug,Clone)]
pub struct Resultado{pub required_strength:f64,pub strength_ratio:f64,pub taper_ratio:f64,pub travel_days:f64,
 pub energy_mwh:f64,pub avg_power_kw:f64,pub feasibility_score:f64,pub verdict:String}
pub const GEO_ALT_KM:f64=35786.0;
pub fn parse(s:&str)->Result<Caso,String>{
 Ok(Caso{payload_kg:json::num(s,"payloadKg").ok_or("payloadKg missing")?,
  climber_speed_kmh:json::num(s,"climberSpeedKmh").ok_or("climberSpeedKmh missing")?,
  material_strength:json::num(s,"materialSpecificStrength").ok_or("materialSpecificStrength missing")?,
  safety_factor:json::num(s,"safetyFactor").unwrap_or(1.5),
  material:json::string(s,"material").unwrap_or_else(||"unspecified".into())})
}
pub fn assess(c:&Caso)->Result<Resultado,String>{
 if c.payload_kg<=0.0||c.climber_speed_kmh<=0.0||c.material_strength<=0.0||c.safety_factor<1.0{
  return Err("payload/speed/strength must be > 0 and safetyFactor >= 1".into());}
 let mu=3.986e14_f64; let re=6.371e6_f64; let rgeo=4.2164e7_f64;
 // Gravitational potential climb per kg, MJ/kg (= MYuri scale for specific strength).
 let delta_u_mj=mu*(1.0/re-1.0/rgeo)/1e6; // ~53.1
 let required=delta_u_mj*c.safety_factor;
 let ratio=c.material_strength/required;
 let taper=(delta_u_mj/c.material_strength).exp();
 let travel_days=GEO_ALT_KM/(c.climber_speed_kmh*24.0);
 let energy_mwh=delta_u_mj*1e6*c.payload_kg/3.6e9;
 let avg_power_kw=energy_mwh*1000.0/(travel_days*24.0);
 let score=(100.0*(ratio/(1.0+ratio))*1.4).min(100.0);
 let verdict=if ratio>=1.0{"material clears the toy strength bar".into()}
  else if ratio>=0.5{"close on paper, not yet a buildable ribbon".into()}
  else{"far from a buildable ribbon with this material".into()};
 Ok(Resultado{required_strength:required,strength_ratio:ratio,taper_ratio:taper,travel_days,
  energy_mwh,avg_power_kw,feasibility_score:score,verdict})
}
pub fn demo_caso()->Caso{Caso{payload_kg:1000.0,climber_speed_kmh:200.0,material_strength:60.0,safety_factor:1.5,material:"carbon-nanotube (theoretical)".into()}}
fn r(x:f64)->String{format!("{:.4}",x)}
pub fn resultado_json(c:&Caso,res:&Resultado)->String{
 format!(r#"{{"material":"{}","geoAltitudeKm":{},"requiredSpecificStrength":{},"materialSpecificStrength":{},"strengthRatio":{},"taperRatio":{},"travelDays":{},"energyMWh":{},"avgPowerKW":{},"feasibilityScore":{},"verdict":"{}","honestLimits":["Toy physics: uniform-ribbon specific-strength scale, no dynamics, weather, debris, radiation or climber engineering.","No known bulk material today is manufactured at the required strength and length; nanotube values are theoretical/small-sample.","A ribbon failure, orbital debris and power beaming are unsolved system problems, not details.","This lab is education, not an engineering design or investment advice."]}}"#,
  json::esc(&c.material),GEO_ALT_KM,r(res.required_strength),r(c.material_strength),r(res.strength_ratio),
  r(res.taper_ratio),r(res.travel_days),r(res.energy_mwh),r(res.avg_power_kw),r(res.feasibility_score),json::esc(&res.verdict))
}
pub fn demo_json()->String{
 let c=demo_caso(); let res=assess(&c).unwrap();
 format!(r#"{{"agent":"ara2079","referenceDate":"2026-12-18","input":{{"payloadKg":1000,"climberSpeedKmh":200,"materialSpecificStrength":60,"safetyFactor":1.5,"material":"carbon-nanotube (theoretical)"}},"result":{}}}"#,resultado_json(&c,&res))
}
