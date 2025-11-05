use std::{process::Command, str::FromStr};

use anyhow::Context;
use clap::Parser;

#[derive(Parser)]
struct Args {
    #[arg(long, value_name = "FROM")]
    from_base: String,
    #[arg(long, value_name = "TO")]
    to_base: String,

    #[arg(long, value_name = "TAGS,...")]
    tags: CommaSeparatedTags,

    #[arg(long, value_name = "SUFFIX")]
    tag_suffix: String,
}

#[derive(Debug, Clone)]
struct CommaSeparatedTags(Vec<String>);

impl FromStr for CommaSeparatedTags {
    type Err = anyhow::Error;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        s.split(',')
            .map(|s| {
                if s.is_empty() {
                    Err(anyhow::anyhow!("Can't have empty tag"))
                } else {
                    Ok(s.to_owned())
                }
            })
            .collect::<anyhow::Result<Vec<String>>>()
            .and_then(|tags| {
                if !tags.is_empty() {
                    Ok(tags)
                } else {
                    Err(anyhow::anyhow!("No tags listed"))
                }
            })
            .map(Self)
    }
}

fn main() -> anyhow::Result<()> {
    let Args {
        from_base,
        to_base,
        tags: CommaSeparatedTags(tags),
        tag_suffix,
    } = Args::parse();

    let images: Vec<(String, String)> = tags
        .iter()
        .map(|tag| {
            let from = format!("{from_base}:{tag}");
            let to = format!("{to_base}:{tag}-{tag_suffix}");
            (from, to)
        })
        .collect();
    let total = images.len();

    images.iter().enumerate().try_for_each(|(i, (from, _))| {
        println!("Pulling {i}/{total}", i = i + 1);
        pull_image(from)
    })?;
    images.iter().enumerate().try_for_each(|(i, (from, to))| {
        println!("Tagging {i}/{total}", i = i + 1);
        retag_image(from, to)
    })?;

    images.iter().enumerate().try_for_each(|(i, (_, to))| {
        println!("Pushing {i}/{total}", i = i + 1);
        push_image(to)
    })?;

    images.iter().enumerate().try_for_each(|(i, (from, to))| {
        println!("Clearing {i}/{total}", i = i + 1);
        clear_image(from)?;
        clear_image(to)?;
        Ok::<(), anyhow::Error>(())
    })?;

    Ok(())
}

fn pull_image(image: &str) -> anyhow::Result<()> {
    println!("Pulling {image}");

    let outputs = Command::new("docker")
        .arg("pull")
        .arg(image)
        .output()
        .context("Failed to get command output")?;

    if outputs.status.success() {
        Ok(())
    } else {
        Err(anyhow::anyhow!("Failed to pull {image}:\n{outputs:?}"))
    }
}

fn retag_image(from: &str, to: &str) -> anyhow::Result<()> {
    println!("Re-tagging image\n\tfrom: {from}\n\tto: {to}");

    let outputs = Command::new("docker")
        .arg("tag")
        .arg(from)
        .arg(to)
        .output()
        .context("Failed to get command output")?;

    if outputs.status.success() {
        Ok(())
    } else {
        Err(anyhow::anyhow!("Failed to re-tag:\n{outputs:?}"))
    }
}

fn push_image(image: &str) -> anyhow::Result<()> {
    println!("Pushing image: {image}");

    let outputs = Command::new("docker")
        .arg("push")
        .arg(image)
        .output()
        .context("Failed to get command output")?;

    if outputs.status.success() {
        Ok(())
    } else {
        Err(anyhow::anyhow!("Failed to push {image}:\n{outputs:?}"))
    }
}

fn clear_image(image: &str) -> anyhow::Result<()> {
    println!("Deleting local image: {image}");

    let outputs = Command::new("docker")
        .arg("image")
        .arg("rm")
        .arg(image)
        .output()
        .context("Failed to get command output")?;

    if outputs.status.success() {
        Ok(())
    } else {
        Err(anyhow::anyhow!("Failed to push {image}:\n{outputs:?}"))
    }
}
