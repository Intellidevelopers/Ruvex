//! Local operator tool. Database access controls determine who can moderate.
use anyhow::{bail, Result};
use clap::{Parser, Subcommand};
use mongodb::bson::{doc, DateTime, Document};
use ruvex_registry_server::mongo::MongoStore;
use uuid::Uuid;

#[derive(Parser)]
#[command(about = "Ruvex registry operator moderation")]
struct Args {
    /// Operator identity recorded in the audit log.
    #[arg(long, env = "RUVEX_MODERATOR")]
    actor: String,
    #[command(subcommand)]
    command: Action,
}
#[derive(Subcommand)]
enum Action {
    Reports {
        #[arg(long, default_value = "open")]
        status: String,
        #[arg(long, default_value_t = 50)]
        limit: i64,
    },
    Resolve {
        report_id: Uuid,
        #[arg(long)]
        dismiss: bool,
        #[arg(long)]
        note: String,
    },
    Hide {
        slug: String,
        #[arg(long)]
        note: String,
    },
    Restore {
        slug: String,
        #[arg(long)]
        note: String,
    },
}
#[tokio::main]
async fn main() -> Result<()> {
    let args = Args::parse();
    if args.actor.trim().is_empty() || args.actor.len() > 200 {
        bail!("operator identity must be 1–200 bytes");
    }
    let pool = MongoStore::from_env().await?;
    match args.command {
        Action::Reports { status, limit } => {
            if !["open", "resolved", "dismissed"].contains(&status.as_str())
                || !(1..=100).contains(&limit)
            {
                bail!("invalid status or limit");
            }
            let mut cursor = pool
                .database
                .collection::<Document>("reports")
                .find(doc! {"status": status})
                .sort(doc! {"created_at": 1})
                .limit(limit)
                .await?;
            let mut reports = Vec::new();
            while cursor.advance().await? {
                let row = cursor.deserialize_current()?;
                reports.push(serde_json::json!({"id": row.get_str("_id")?, "template": row.get_str("template_slug")?, "reason": row.get_str("reason")?, "status": row.get_str("status")?, "created": row.get_datetime("created_at")?.try_to_rfc3339_string()?}));
            }
            println!("{}", serde_json::to_string_pretty(&reports)?);
        }
        Action::Resolve {
            report_id,
            dismiss,
            note,
        } => {
            validate_note(&note)?;
            let status = if dismiss { "dismissed" } else { "resolved" };
            let result = pool.database.collection::<Document>("reports").update_one(
                doc! {"_id": report_id.to_string(), "status": "open"},
                doc! {"$set": {"status": status, "resolution_note": &note, "resolved_at": DateTime::now(), "moderation": audit(status, &note, &args.actor)}}
            ).await?;
            if result.modified_count != 1 {
                bail!("open report not found");
            }
            println!("Report {status}.");
        }
        Action::Hide { slug, note } => {
            change_visibility(&pool, &args.actor, &slug, &note, "hidden").await?
        }
        Action::Restore { slug, note } => {
            change_visibility(&pool, &args.actor, &slug, &note, "visible").await?
        }
    }
    Ok(())
}
fn validate_note(note: &str) -> Result<()> {
    if note.trim().is_empty() || note.len() > 2000 {
        bail!("moderation note must be 1–2000 bytes");
    }
    Ok(())
}
fn audit(action: &str, note: &str, actor: &str) -> Document {
    doc! {"id": Uuid::new_v4().to_string(), "action": action, "note": note, "actor": actor, "created_at": DateTime::now()}
}
async fn change_visibility(
    pool: &MongoStore,
    actor: &str,
    slug: &str,
    note: &str,
    visibility: &str,
) -> Result<()> {
    ruvex_core::paths::slug(slug)?;
    validate_note(note)?;
    let result = pool.database.collection::<Document>("templates").update_one(
        doc! {"slug": slug, "visibility": {"$ne": visibility}},
        doc! {"$set": {"visibility": visibility, "updated_at": DateTime::now()}, "$push": {"moderation": {"$each": [audit(visibility, note, actor)], "$slice": -1000}}}
    ).await?;
    if result.modified_count != 1 {
        bail!("template missing or already {visibility}");
    }
    println!("Template is now {visibility}.");
    Ok(())
}
