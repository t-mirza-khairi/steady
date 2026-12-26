mod english;
mod files;
mod gym;
mod labs;
mod materials;
mod records;
mod reminder;
mod review;
mod commands;
mod mcp;
mod plan;
mod presentations;
mod assignments;
#[cfg(test)]
mod tests;

fn main() -> std::io::Result<()> {
    if std::env::args().any(|a| a == "--mcp") {
        return mcp::serve();
    }
    commands::run();
    Ok(())
}
