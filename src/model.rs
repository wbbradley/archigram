#[derive(Debug)]
pub struct Diagram {
    pub title: Option<String>,
    pub rows: Vec<Row>,
    pub dependencies: Vec<Dependency>,
}

#[derive(Debug)]
pub struct Row {
    pub lanes: Vec<Lane>,
}

#[derive(Debug)]
pub struct Lane {
    pub name: String,
    pub components: Vec<Component>,
}

#[derive(Debug)]
pub struct Component {
    pub id: String,
    pub label: String,
}

#[derive(Debug)]
pub struct Dependency {
    pub from: String,
    pub to: String,
}
