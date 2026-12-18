
use ara2079::{grafico,nucleo,web};
#[test] fn required_strength_scale(){let r=nucleo::assess(&nucleo::demo_caso()).unwrap();assert!((r.required_strength-79.6).abs()<1.0);}
#[test] fn demo_below_bar_honestly(){let r=nucleo::assess(&nucleo::demo_caso()).unwrap();assert!(r.strength_ratio<1.0);}
#[test] fn stronger_material_raises_ratio(){let mut c=nucleo::demo_caso();c.material_strength=120.0;
 assert!(nucleo::assess(&c).unwrap().strength_ratio>nucleo::assess(&nucleo::demo_caso()).unwrap().strength_ratio);}
#[test] fn travel_days(){let r=nucleo::assess(&nucleo::demo_caso()).unwrap();assert!((r.travel_days-7.455).abs()<0.01);}
#[test] fn invalid_rejected(){let mut c=nucleo::demo_caso();c.payload_kg=0.0;assert!(nucleo::assess(&c).is_err());}
#[test] fn parse_example(){let c=nucleo::parse(r#"{"payloadKg":500,"climberSpeedKmh":100,"materialSpecificStrength":10,"safetyFactor":2,"material":"x"}"#).unwrap();
 assert_eq!(c.payload_kg,500.0);assert_eq!(c.material,"x");}
#[test] fn demo_deterministic(){assert_eq!(nucleo::demo_json(),nucleo::demo_json());}
#[test] fn grafico_accent(){assert!(grafico::grafico_svg().contains("#818cf8"));}
#[test] fn i18n_keys_three_times_each(){let h=web::pagina();
 for k in ["title","sub","payload","speed","strength","safety","material","run","result","score","ratio","days","energy","limits","note"]{
  assert_eq!(h.matches(&format!("\"{}\":",k)).count(),3,"key {}",k);}}
#[test] fn page_selector_localstorage_en_default(){let h=web::pagina();
 assert!(h.contains("data-l=\"pt\"")&&h.contains("localStorage")&&h.contains("||\"en\""));}
#[test] fn readmes_link_each_other(){for f in ["README.md","README.pt-BR.md","README.es.md"]{
 let t=std::fs::read_to_string(f).unwrap();assert!(t.contains("README.pt-BR.md")&&t.contains("README.es.md"));}}
