use std::{collections::BTreeMap, fmt::Display, process::Command};

use anyhow::Context;
use clap::Parser;

#[derive(Parser)]
struct Args {
    /// Get this original base.
    #[arg(long, value_name = "FROM")]
    from_base: String,
    /// Re-tag to this base.
    #[arg(long, value_name = "TO")]
    to_base: String,

    /// Suffix to add to tag, such as this: `tag-suffix`.
    #[arg(long, value_name = "SUFFIX")]
    tag_suffix: String,

    /// Space separated image tags.
    #[arg(required = true)]
    tags: Vec<String>,
}

struct DuplicatedTags<'a>(Vec<&'a str>);

impl<'a> DuplicatedTags<'a> {
    pub fn find_in(collection: &'a [impl AsRef<str>]) -> Option<Self> {
        let mut unique: BTreeMap<&str, u32> = BTreeMap::new();
        collection.iter().for_each(|tag| {
            unique
                .entry(tag.as_ref())
                .and_modify(|count| *count += 1)
                .or_insert(0);
        });
        let dupes: Vec<_> = unique
            .into_iter()
            .filter_map(|(tag, count)| (count > 0).then_some(tag))
            .collect();
        if !dupes.is_empty() {
            Some(Self(dupes))
        } else {
            None
        }
    }
}

impl Display for DuplicatedTags<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let Self(tags) = self;
        let mut tags = tags.iter();
        let Some(first) = tags.next() else {
            return Ok(());
        };
        write!(f, "{first}")?;
        tags.try_for_each(|tag| write!(f, ", {tag}"))
    }
}

fn main() -> anyhow::Result<()> {
    let args = Args::parse();
    if let Some(duplicates) = DuplicatedTags::find_in(&args.tags) {
        return Err(anyhow::anyhow!(
            "The followins tags appear more than once: {duplicates}"
        ));
    }

    run(args)
}
fn run(
    Args {
        from_base,
        to_base,
        tag_suffix,
        tags,
    }: Args,
) -> anyhow::Result<()> {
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
    println!("Re-tagging image\n\tfrom: {from}\n\tto:   {to}");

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
