//! Hub catalog of family 20xx (2000-2098), embedded from the family registry.
use crate::json::{escape, get_string};

#[derive(Debug, Clone)]
pub struct Entry {
    pub n: u32,
    pub name: &'static str,
    pub function: &'static str,
    pub lang: &'static str,
    pub port: u32,
}

pub const CATALOG: &[(u32, &str, &str, &str, u32)] = &[
    (2000, "Arquiteto de Futuros · Robôs Domésticos", "desenha cenários de robôs em casa, com riscos e limites", "Go", 20000),
    (2001, "Home Robot Task Planner", "plans household robot tasks, schedules and no-go zones", "TypeScript", 20010),
    (2002, "Robot Vacuum Route Lab", "coverage patterns and obstacle handling for robot vacuums", "Python", 20020),
    (2003, "Delivery Drone Planner", "last-mile drone delivery routes, payload and weather limits", "Rust", 20030),
    (2004, "Warehouse Robot Fleet Board", "warehouse robot fleet tasks, charging and aisle traffic", "Go", 20040),
    (2005, "Autonomous Tractor Planner", "field passes, headlands and safety zones for driverless tractors", "TypeScript", 20050),
    (2006, "Self-Driving Sensor Lab", "lidar, camera and radar sensor fusion explainer", "Python", 20060),
    (2007, "Autopilot Decision Notebook", "how driver assistance decides, with honest capability levels", "Rust", 20070),
    (2008, "Robot Arm Safety Planner", "collaborative robot arm zones, speed and stopping distance", "Go", 20080),
    (2009, "Humanoid Balance Lab", "balance, gait and fall recovery intuition for humanoid robots", "TypeScript", 20090),
    (2010, "Swarm Robotics Simulator", "simple swarm rules: separation, alignment and cohesion", "Python", 20100),
    (2011, "Drone Survey Planner", "aerial survey grids, overlap and ground resolution planner", "Rust", 20110),
    (2012, "Underwater Robot Mission Planner", "AUV missions, buoyancy, currents and recovery planner", "Go", 20120),
    (2013, "Space Robot Operations Notebook", "planetary rover operations, delays and autonomy notebook", "TypeScript", 20130),
    (2014, "Surgical Robot Explainer", "surgical robot systems, precision and human control explainer", "Python", 20140),
    (2015, "Rehabilitation Robot Planner", "rehab exoskeleton and therapy robot session planner", "Rust", 20150),
    (2016, "Elder Care Robot Scenarios", "care robot scenarios with dignity, privacy and limits", "Go", 20160),
    (2017, "Hospital Logistics Robot Board", "hospital delivery robots, elevators and sterile routes board", "TypeScript", 20170),
    (2018, "Hotel Service Robot Planner", "hotel service robot tasks and guest interaction planner", "Python", 20180),
    (2019, "Restaurant Robot Kitchen Lab", "robot kitchen stations, timing and food safety lab", "Rust", 20190),
    (2020, "Construction Robot Planner", "bricklaying, printing and inspection robots on site planner", "Go", 20200),
    (2021, "3D Printed House Planner", "construction 3D printing layers, materials and curing planner", "TypeScript", 20210),
    (2022, "Infrastructure Inspection Drone Lab", "bridge and tower inspection flight planner", "Python", 20220),
    (2023, "Power Line Robot Inspector", "power line inspection robots and fault log", "Rust", 20230),
    (2024, "Pipeline Robot Notebook", "in-pipe inspection robots, leaks and distance log", "Go", 20240),
    (2025, "Mining Automation Planner", "autonomous haul trucks and mine safety zones planner", "TypeScript", 20250),
    (2026, "Port Automation Board", "automated cranes, AGVs and container yard board", "Python", 20260),
    (2027, "Airport Ground Robot Planner", "baggage, towing and guidance robots at airports planner", "Rust", 20270),
    (2028, "Smart Traffic Signal Lab", "adaptive traffic signals and green wave laboratory", "Go", 20280),
    (2029, "Autonomous Bus Scenario Planner", "driverless bus routes, stops and supervision scenarios", "TypeScript", 20290),
    (2030, "Robotaxi Fleet Simulator", "robotaxi dispatch, charging and empty-mile simulator", "Python", 20300),
    (2031, "Sidewalk Delivery Robot Planner", "sidewalk robot routes, crossings and courtesy rules planner", "Rust", 20310),
    (2032, "Smart Home Autonomy Notebook", "home automation rules, sensors and failure modes notebook", "Go", 20320),
    (2033, "Energy Home Autopilot Lab", "home energy autopilot: solar, battery and loads lab", "TypeScript", 20330),
    (2034, "Smart Grid Flexibility Planner", "demand response and grid flexibility planner", "Python", 20340),
    (2035, "Autonomous Greenhouse Planner", "greenhouse climate, irrigation and robot scouting planner", "Rust", 20350),
    (2036, "Precision Livestock Robot Notebook", "livestock monitoring robots and welfare notebook", "Go", 20360),
    (2037, "Ocean Cleanup Robot Scenarios", "ocean cleanup systems, currents and bycatch scenarios", "TypeScript", 20370),
    (2038, "Wildfire Detection Drone Planner", "wildfire lookout drones, smoke detection and alert planner", "Python", 20380),
    (2039, "Disaster Response Robot Planner", "search and rescue robots, rubble and communications planner", "Rust", 20390),
    (2040, "Firefighting Robot Notebook", "firefighting robots, heat limits and water supply notebook", "Go", 20400),
    (2041, "Decontamination Robot Lab", "hazardous cleanup robots and exclusion zones lab", "TypeScript", 20410),
    (2042, "AI Agent Workflow Designer", "designs local AI agent workflows with tools and checkpoints", "Python", 20420),
    (2043, "Multi-Agent Coordination Lab", "task allocation and negotiation between software agents lab", "Rust", 20430),
    (2044, "Human in the Loop Designer", "where humans approve, override and audit autonomous systems", "Go", 20440),
    (2045, "Autonomy Levels Explainer", "levels of autonomy across cars, drones and robots explainer", "TypeScript", 20450),
    (2046, "Robot Ethics Scenario Lab", "ethical dilemmas for robots with structured argument lab", "Python", 20460),
    (2047, "AI Safety Checklist Builder", "pre-deployment safety checklist for AI systems builder", "Rust", 20470),
    (2048, "Model Evaluation Notebook", "evaluate AI models with tasks, metrics and failure log", "Go", 20480),
    (2049, "Prompt Engineering Lab", "prompt patterns, examples and evaluation laboratory", "TypeScript", 20490),
    (2050, "Local AI Privacy Planner", "run AI locally: models, data boundaries and privacy planner", "Python", 20500),
    (2051, "Digital Twin Builder", "build a simple digital twin of a room, machine or process", "Rust", 20510),
    (2052, "Predictive Maintenance Lab", "sensor trends and failure prediction laboratory", "Go", 20520),
    (2053, "Factory Digital Twin Board", "factory line twin with bottlenecks and what-if board", "TypeScript", 20530),
    (2054, "Smart City Scenarios Atlas", "smart city systems, benefits and surveillance risks atlas", "Python", 20540),
    (2055, "Future Mobility Atlas", "future transport modes and city scenarios atlas", "Rust", 20550),
    (2056, "Future of Work Scenarios", "automation and jobs scenarios with skills transitions", "Go", 20560),
    (2057, "Universal Basic Services Notebook", "public services futures and funding scenarios notebook", "TypeScript", 20570),
    (2058, "Climate Adaptation Futures Lab", "climate adaptation scenarios for cities and farms lab", "Python", 20580),
    (2059, "Energy Transition Scenario Planner", "renewables, storage and demand transition scenarios", "Rust", 20590),
    (2060, "Food Futures Lab", "vertical farms, proteins and food system futures lab", "Go", 20600),
    (2061, "Water Futures Planner", "water reuse, desalination and scarcity scenarios planner", "TypeScript", 20610),
    (2062, "Space Settlement Futures Notebook", "Moon and Mars settlement scenarios with resource loops", "Python", 20620),
    (2063, "Longevity Futures Explainer", "aging, healthspan and care futures explainer, honest limits", "Rust", 20630),
    (2064, "Education Futures Planner", "AI tutors, classrooms and credentials futures planner", "Go", 20640),
    (2065, "Democracy and AI Notebook", "AI in elections, media and public debate notebook", "TypeScript", 20650),
    (2066, "Synthetic Media Detector Guide", "deepfakes and synthetic media verification guide", "Python", 20660),
    (2067, "Robot Rights Debate Lab", "structured debate on robot status and responsibility lab", "Rust", 20670),
    (2068, "Consciousness and Machines Explainer", "machine consciousness claims and tests explainer", "Go", 20680),
    (2069, "AGI Scenarios Notebook", "artificial general intelligence scenarios, timelines and uncertainty", "TypeScript", 20690),
    (2070, "Transhumanism Futures Atlas", "human enhancement technologies and debates atlas", "Python", 20700),
    (2071, "Brain Computer Interface Explainer", "BCI signals, uses and limits explainer", "Rust", 20710),
    (2072, "Neural Prosthetics Notebook", "prosthetics, feedback and rehabilitation technology notebook", "Go", 20720),
    (2073, "Wearable Health Futures Lab", "wearable sensing futures with privacy laboratory", "TypeScript", 20730),
    (2074, "Ambient Computing Planner", "invisible interfaces, sensors and consent planner", "Python", 20740),
    (2075, "Augmented Reality World Builder", "AR layers, anchors and everyday scenarios builder", "Rust", 20750),
    (2076, "Virtual Worlds Economy Notebook", "virtual goods, work and governance notebook", "Go", 20760),
    (2077, "Quantum Computing Futures Lab", "quantum computing uses, timelines and honest limits lab", "TypeScript", 20770),
    (2078, "Fusion Energy Futures Notebook", "fusion milestones, materials and grid scenarios notebook", "Python", 20780),
    (2079, "Space Elevator Feasibility Lab", "space elevator physics and materials feasibility lab", "Rust", 20790),
    (2080, "Asteroid Mining Scenarios", "asteroid resources, missions and economics scenarios", "Go", 20800),
    (2081, "Orbital Habitats Planner", "rotating habitats, gravity and life support planner", "TypeScript", 20810),
    (2082, "Generation Ship Notebook", "multi-generation starship ecology and society notebook", "Python", 20820),
    (2083, "Cryonics and Life Extension Claims Lab", "life extension claims evidence checker laboratory", "Rust", 20830),
    (2084, "Geoengineering Scenarios Lab", "solar geoengineering scenarios, risks and governance lab", "Go", 20840),
    (2085, "Carbon Removal Futures Planner", "carbon removal methods, scale and permanence planner", "TypeScript", 20850),
    (2086, "Biodiversity Tech Notebook", "sensors, DNA sampling and conservation technology notebook", "Python", 20860),
    (2087, "De-extinction Scenarios Lab", "de-extinction science, ecology and ethics scenarios", "Rust", 20870),
    (2088, "Synthetic Biology Futures Atlas", "engineered organisms, biosafety and applications atlas", "Go", 20880),
    (2089, "Personal Robot Companion Scenarios", "companion robots, attachment and boundaries scenarios", "TypeScript", 20890),
    (2090, "Robot Pet Notebook", "robot pets for therapy and home, benefits and limits", "Python", 20900),
    (2091, "Autonomous Art Studio Lab", "generative art systems, authorship and curation lab", "Rust", 20910),
    (2092, "AI Music Futures Notebook", "AI composition, performance and rights notebook", "Go", 20920),
    (2093, "Future Sports with Robots Lab", "robot leagues, exoskeleton sports and new games lab", "TypeScript", 20930),
    (2094, "Smart Clothing Futures Planner", "e-textiles, heating, sensing and washing planner", "Python", 20940),
    (2095, "Self Healing Materials Lab", "self-healing concrete, polymers and coatings laboratory", "Rust", 20950),
    (2096, "Programmable Matter Explainer", "shape-changing materials and swarm matter explainer", "Go", 20960),
    (2097, "Nanorobot Scenarios Notebook", "medical nanorobots: promises, physics and timelines notebook", "TypeScript", 20970),
    (2098, "Future Timeline Builder", "build evidence-based future timelines with uncertainty bands", "Python", 20980)
];

#[derive(Debug, Clone)]
pub struct SearchInput { pub query: String, pub lang: String }

#[derive(Debug, Clone)]
pub struct Summary {
    pub entries: Vec<Entry>,
    pub count: usize,
    pub go: usize,
    pub typescript: usize,
    pub python: usize,
    pub rust: usize,
}

pub fn all_entries() -> Vec<Entry> {
    CATALOG.iter()
        .map(|&(n, name, function, lang, port)| Entry { n, name, function, lang, port })
        .collect()
}

pub fn demo_input() -> SearchInput {
    SearchInput { query: String::new(), lang: String::new() }
}

pub fn parse_input(src: &str) -> Result<SearchInput, String> {
    Ok(SearchInput {
        query: get_string(src, "query").unwrap_or_default(),
        lang: get_string(src, "lang").unwrap_or_default(),
    })
}

pub fn search_catalog(input: &SearchInput) -> Result<Summary, String> {
    let lang = input.lang.trim();
    if !lang.is_empty()
        && !["Go", "TypeScript", "Python", "Rust"].iter().any(|l| l.eq_ignore_ascii_case(lang))
    {
        return Err(format!("unknown lang: {}", input.lang));
    }
    let q = input.query.trim().to_lowercase();
    let entries: Vec<Entry> = all_entries().into_iter().filter(|e| {
        (lang.is_empty() || e.lang.eq_ignore_ascii_case(lang))
            && (q.is_empty()
                || e.name.to_lowercase().contains(&q)
                || e.function.to_lowercase().contains(&q)
                || e.n.to_string().contains(&q)
                || format!("ara{}", e.n).contains(&q))
    }).collect();
    let all = all_entries();
    let count_lang = |l: &str| all.iter().filter(|e| e.lang == l).count();
    Ok(Summary {
        count: entries.len(),
        entries,
        go: count_lang("Go"),
        typescript: count_lang("TypeScript"),
        python: count_lang("Python"),
        rust: count_lang("Rust"),
    })
}

pub fn entry_link(n: u32) -> String {
    format!("https://github.com/allyxzs/ara{}", n)
}

pub fn result_json(s: &Summary) -> String {
    let entries: Vec<String> = s.entries.iter().map(|e| format!(
        "{{\"n\":{},\"name\":\"{}\",\"function\":\"{}\",\"lang\":\"{}\",\"port\":{},\"link\":\"{}\"}}",
        e.n, escape(e.name), escape(e.function), e.lang, e.port, entry_link(e.n))).collect();
    format!(
        "{{\"count\":{},\"total\":99,\"by_language\":{{\"Go\":{},\"TypeScript\":{},\"Python\":{},\"Rust\":{}}},\"entries\":[{}]}}",
        s.count, s.go, s.typescript, s.python, s.rust, entries.join(","))
}

pub fn result_json_pretty(s: &Summary) -> String {
    let entries: Vec<String> = s.entries.iter().map(|e| format!(
        "    {{\"n\": {}, \"name\": \"{}\", \"function\": \"{}\", \"lang\": \"{}\", \"port\": {}, \"link\": \"{}\"}}",
        e.n, escape(e.name), escape(e.function), e.lang, e.port, entry_link(e.n))).collect();
    format!(
        "{{\n  \"count\": {},\n  \"total\": 99,\n  \"by_language\": {{\"Go\": {}, \"TypeScript\": {}, \"Python\": {}, \"Rust\": {}}},\n  \"entries\": [\n{}\n  ]\n}}",
        s.count, s.go, s.typescript, s.python, s.rust, entries.join(",\n"))
}
