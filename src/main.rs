use structopt::StructOpt;
use convert2sslocal::{
    client::fetch_subscription,
    config::{load_config, save_config, update_proxy_section, update_servers_in_file},
    converter::convert_to_shadowsocks,
    filter::filter_proxies,
    parser::parse_clash,
};
use std::path::PathBuf;

#[derive(StructOpt, Debug)]
#[structopt(
    name = "convert2sslocal",
    about = "Convert Clash subscriptions to Shadowsocks Rust format"
)]
struct Args {
    /// Clash subscription URL
    #[structopt(short, long)]
    url: String,

    /// Output YAML configuration file path
    #[structopt(short, long)]
    output: PathBuf,

    /// Input YAML configuration file to read as base (preserve non-proxy settings)
    #[structopt(short, long)]
    input: Option<PathBuf>,

    /// Regex pattern to filter proxies by name
    #[structopt(short, long)]
    filter: Option<String>,

    /// Deprecated: Use --input instead. Update existing config file instead of replacing it
    #[structopt(long)]
    update_existing: bool,

    /// Force re-fetch from URL, bypass cache
    #[structopt(long)]
    force: bool,
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    env_logger::init();

    let args = Args::from_args();

    println!("Fetching subscription from: {}", args.url);
    let subscription_data = fetch_subscription(&args.url, args.force).await?;

    println!("Parsing Clash format...");
    let mut proxies = parse_clash(&subscription_data)?;
    println!("Found {} proxies", proxies.len());

    if let Some(pattern) = &args.filter {
        println!("Filtering proxies with pattern: {}", pattern);
        proxies = filter_proxies(proxies, pattern)?;
        println!("Filtered to {} proxies", proxies.len());
    }

    println!("Converting to Shadowsocks format...");
    let ss_config = convert_to_shadowsocks(proxies)?;

    println!("Processing configuration file: {}", args.output.display());

    // If input file provided, update only servers section while preserving everything else
    if let Some(input_path) = &args.input {
        println!("Loading base configuration from: {}", input_path.display());
        update_servers_in_file(input_path, &args.output, ss_config.servers.clone())?;
        println!("Saved configuration to: {}", args.output.display());
        println!("✓ Successfully updated {} proxies", ss_config.servers.len());
    } else {
        // Create new config or update existing output file
        let mut final_config = if args.update_existing && args.output.exists() {
            println!("Loading existing output configuration: {}", args.output.display());
            load_config(&args.output)?
        } else {
            Default::default()
        };

        update_proxy_section(&mut final_config, ss_config.servers.clone());

        println!("Saving configuration to: {}", args.output.display());
        save_config(&args.output, &final_config)?;

        println!("✓ Successfully converted {} proxies", final_config.servers.len());
    }
    Ok(())
}
