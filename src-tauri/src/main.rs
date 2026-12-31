mod chat;
mod files;
mod records;
mod review;
mod commands;
mod mcp;
mod plan;
mod assignments;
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
