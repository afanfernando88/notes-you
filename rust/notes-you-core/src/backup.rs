use crate::error::{CoreError, CoreResult};
use crate::models::{BackupSnapshot, JournalEntry, Note};

pub const BACKUP_SCHEMA_VERSION: u32 = 1;

/// Codec boundary enabling future v2 password encryption (AES-256-GCM / Argon2)
/// without changing higher-level backup or UI contracts.
pub trait PayloadCodec: Send + Sync {
    fn encode(&self, plaintext: &[u8]) -> CoreResult<Vec<u8>>;
    fn decode(&self, payload: &[u8]) -> CoreResult<Vec<u8>>;
}

pub struct PlainJsonCodec;

impl PayloadCodec for PlainJsonCodec {
    fn encode(&self, plaintext: &[u8]) -> CoreResult<Vec<u8>> {
        Ok(plaintext.to_vec())
    }

    fn decode(&self, payload: &[u8]) -> CoreResult<Vec<u8>> {
        Ok(payload.to_vec())
    }
}

pub fn serialize_backup(snapshot: &BackupSnapshot, codec: &dyn PayloadCodec) -> CoreResult<String> {
    let raw = serde_json::to_vec_pretty(snapshot)?;
    let encoded = codec.encode(&raw)?;
    String::from_utf8(encoded).map_err(|e| CoreError::Serialization(e.to_string()))
}

pub fn deserialize_backup(payload: &str, codec: &dyn PayloadCodec) -> CoreResult<BackupSnapshot> {
    let decoded = codec.decode(payload.as_bytes())?;
    let snapshot: BackupSnapshot = serde_json::from_slice(&decoded)?;
    if snapshot.schema_version == 0 || snapshot.schema_version > BACKUP_SCHEMA_VERSION {
        return Err(CoreError::UnsupportedBackupVersion(
            snapshot.schema_version.to_string(),
        ));
    }
    Ok(snapshot)
}

pub fn note_to_markdown(note: &Note) -> String {
    let mut out = String::new();
    out.push_str("---\n");
    out.push_str(&format!("id: {}\n", note.id));
    out.push_str(&format!("title: \"{}\"\n", note.title.replace('"', "\\\"")));
    if !note.tags.is_empty() {
        out.push_str(&format!("tags: [{}]\n", note.tags.join(", ")));
    }
    out.push_str(&format!("pinned: {}\n", note.is_pinned));
    out.push_str(&format!("updated_at: {}\n", note.updated_at));
    out.push_str("---\n\n");
    if !note.title.trim().is_empty() {
        out.push_str(&format!("# {}\n\n", note.title));
    }
    out.push_str(&note.body);
    if !out.ends_with('\n') {
        out.push('\n');
    }
    out
}

pub fn journal_to_markdown(entry: &JournalEntry) -> String {
    let mut out = String::new();
    out.push_str("---\n");
    out.push_str(&format!("date: {}\n", entry.entry_date));
    out.push_str(&format!("mood: {}\n", entry.mood));
    if let Some(prompt) = &entry.prompt
        && !prompt.trim().is_empty()
    {
        out.push_str(&format!("prompt: \"{}\"\n", prompt.replace('"', "\\\"")));
    }
    out.push_str("---\n\n");
    out.push_str(&format!("# Journal — {}\n\n", entry.entry_date));
    if let Some(prompt) = &entry.prompt
        && !prompt.trim().is_empty()
    {
        out.push_str(&format!("> {}\n\n", prompt));
    }
    out.push_str(&entry.body);
    if !out.ends_with('\n') {
        out.push('\n');
    }
    out
}
