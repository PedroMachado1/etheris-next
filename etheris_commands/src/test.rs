use crate::prelude::*;

#[command("test")]
#[name("test")]
#[character_required(false)]
pub async fn test(mut ctx: CommandContext) -> anyhow::Result<()> {
    let author = ctx.author().await?;
    if !config::is_admin(author.id.get()) {
        return Ok(());
    }

    Ok(())
}
