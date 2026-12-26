mod files;
mod records;
mod review;
mod commands;
mod plan;
mod assignments;
#[cfg(test)]
mod tests;

fn main() {
    commands::run();
}
