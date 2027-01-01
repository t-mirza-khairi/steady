mod chat;
mod db;
mod english;
mod files;
mod gym;
mod labs;
mod materials;
mod migrate;
mod office;
mod records;
mod reminder;
mod review;
mod commands;
mod mcp;
mod plan;
mod presentations;
mod assignments;
mod widget;
#[cfg(test)]
mod tests;

fn main() -> std::io::Result<()> {
    if std::env::args().any(|a| a == "--mcp") {
        return mcp::serve();
    }
    if std::env::args().any(|a| a == "--chat") {
        return chat::run();
    }
    commands::run();
    Ok(())
}
