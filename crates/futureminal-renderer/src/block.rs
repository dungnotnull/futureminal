//! Block-based output model (inspired by Warp).
//!
//! In Futureminal, each command input and its corresponding output form
//! an atomic "block". Blocks can be:
//! - Pinned (anchored at top for reference)
//! - Folded (truncated with an expand button)
//! - Exported (PNG, SVG, Markdown, HTML)
//! - Searched (full-text indexed)
//! - AI-annotated (explanations attached)

use serde::{Deserialize, Serialize};
use std::time::{Duration, Instant};
use tracing::{debug, info};

/// Unique identifier for a block.
pub type BlockId = uuid::Uuid;

/// A block represents one command and its output in the terminal.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Block {
    pub id: BlockId,
    pub input: InputBlock,
    pub output: OutputBlock,
    pub status: BlockStatus,
    pub metadata: BlockMetadata,
}

/// The command input portion of a block.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct InputBlock {
    pub command: String,
    pub working_dir: Option<std::path::PathBuf>,
    pub timestamp: chrono::DateTime<chrono::Utc>,
    pub shell: String,
}

/// The command output portion of a block.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct OutputBlock {
    pub lines: Vec<OutputLine>,
    pub exit_code: Option<i32>,
    pub duration: Option<Duration>,
    pub max_width: usize,
    pub folded: bool,
    pub fold_after: usize, // Lines visible when folded
}

/// A single line of output within a block.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct OutputLine {
    pub content: String,
    pub is_stderr: bool,
    pub hyperlink: Option<Hyperlink>,
}

/// An OSC 8 hyperlink embedded in output.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Hyperlink {
    pub params: String,
    pub uri: String,
}

/// Execution status of a block.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
pub enum BlockStatus {
    Running,
    Success,
    Failed,
    Cancelled,
}

/// Metadata and user actions for a block.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
pub struct BlockMetadata {
    pub pinned: bool,
    pub bookmarked: bool,
    pub ai_annotation: Option<String>,
    pub tags: Vec<String>,
}

impl Block {
    /// Create a new block from a command string.
    pub fn new(command: impl Into<String>) -> Self {
        let now = chrono::Utc::now();
        Self {
            id: BlockId::new_v4(),
            input: InputBlock {
                command: command.into(),
                working_dir: std::env::current_dir().ok(),
                timestamp: now,
                shell: std::env::var("SHELL").unwrap_or_else(|_| "/bin/sh".into()),
            },
            output: OutputBlock {
                lines: Vec::new(),
                exit_code: None,
                duration: None,
                max_width: 0,
                folded: false,
                fold_after: 10,
            },
            status: BlockStatus::Running,
            metadata: BlockMetadata::default(),
        }
    }

    /// Append a line of stdout to the block.
    pub fn append_stdout(&mut self, line: impl Into<String>) {
        let text = line.into();
        self.output.max_width = self.output.max_width.max(text.len());
        self.output.lines.push(OutputLine {
            content: text,
            is_stderr: false,
            hyperlink: None,
        });
    }

    /// Append a line of stderr to the block.
    pub fn append_stderr(&mut self, line: impl Into<String>) {
        let text = line.into();
        self.output.max_width = self.output.max_width.max(text.len());
        self.output.lines.push(OutputLine {
            content: text,
            is_stderr: true,
            hyperlink: None,
        });
    }

    /// Mark the block as completed with the given exit code.
    pub fn complete(&mut self, exit_code: i32, duration: Duration) {
        self.output.exit_code = Some(exit_code);
        self.output.duration = Some(duration);
        self.status = if exit_code == 0 {
            BlockStatus::Success
        } else {
            BlockStatus::Failed
        };
        debug!("Block {} completed with exit code {} in {:?}", self.id, exit_code, duration);
    }

    /// Mark the block as cancelled.
    pub fn cancel(&mut self) {
        self.status = BlockStatus::Cancelled;
        info!("Block {} was cancelled", self.id);
    }

    /// Toggle the folded state of the output.
    pub fn toggle_fold(&mut self) {
        self.output.folded = !self.output.folded;
    }

    /// Returns the visible lines (respecting fold state).
    pub fn visible_lines(&self) -> &[OutputLine] {
        if self.output.folded {
            &self.output.lines[..self.output.fold_after.min(self.output.lines.len())]
        } else {
            &self.output.lines
        }
    }

    /// Returns the total number of output lines.
    pub fn total_lines(&self) -> usize {
        self.output.lines.len()
    }

    /// Export the block as Markdown.
    pub fn to_markdown(&self) -> String {
        let mut md = String::new();
        md.push_str("```bash\n");
        md.push_str(&self.input.command);
        md.push_str("\n```\n\n");
        if let Some(code) = self.output.exit_code {
            md.push_str(&format!("_Exit code: {}_\n\n", code));
        }
        for line in &self.output.lines {
            md.push_str(&line.content);
            md.push('\n');
        }
        md
    }

    /// Export the block as plain text.
    pub fn to_text(&self) -> String {
        let mut text = String::new();
        text.push_str(&self.input.command);
        text.push('\n');
        for line in &self.output.lines {
            text.push_str(&line.content);
            text.push('\n');
        }
        text
    }
}

/// A collection of blocks with search and navigation.
#[derive(Debug, Clone, Default)]
pub struct BlockList {
    blocks: Vec<Block>,
}

impl BlockList {
    /// Create an empty block list.
    pub fn new() -> Self {
        Self::default()
    }

    /// Append a block.
    pub fn push(&mut self, block: Block) {
        self.blocks.push(block);
    }

    /// Find blocks matching a text query (searches input command and output).
    pub fn search(&self, query: &str) -> Vec<&Block> {
        let lower = query.to_lowercase();
        self.blocks
            .iter()
            .filter(|b| {
                b.input.command.to_lowercase().contains(&lower)
                    || b.output.lines.iter().any(|l| l.content.to_lowercase().contains(&lower))
            })
            .collect()
    }

    /// Returns the block with the given ID.
    pub fn get(&self, id: BlockId) -> Option<&Block> {
        self.blocks.iter().find(|b| b.id == id)
    }

    /// Returns a mutable reference to the block with the given ID.
    pub fn get_mut(&mut self, id: BlockId) -> Option<&mut Block> {
        self.blocks.iter_mut().find(|b| b.id == id)
    }

    /// Returns the last block (typically the currently active one).
    pub fn last(&self) -> Option<&Block> {
        self.blocks.last()
    }

    /// Returns a mutable reference to the last block.
    pub fn last_mut(&mut self) -> Option<&mut Block> {
        self.blocks.last_mut()
    }

    /// Total number of blocks.
    pub fn len(&self) -> usize {
        self.blocks.len()
    }

    /// Returns true if there are no blocks.
    pub fn is_empty(&self) -> bool {
        self.blocks.is_empty()
    }

    /// Total number of output lines across all blocks.
    pub fn total_output_lines(&self) -> usize {
        self.blocks.iter().map(|b| b.total_lines()).sum()
    }

    /// Iterate over all blocks.
    pub fn iter(&self) -> impl Iterator<Item = &Block> {
        self.blocks.iter()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_block_lifecycle() {
        let mut block = Block::new("echo hello");
        assert_eq!(block.status, BlockStatus::Running);

        block.append_stdout("hello");
        assert_eq!(block.total_lines(), 1);

        block.complete(0, Duration::from_millis(42));
        assert_eq!(block.status, BlockStatus::Success);
        assert_eq!(block.output.exit_code, Some(0));
    }

    #[test]
    fn test_block_search() {
        let mut list = BlockList::new();
        let mut b1 = Block::new("grep foo");
        b1.append_stdout("foo bar");
        list.push(b1);

        let mut b2 = Block::new("ls -la");
        b2.append_stdout("total 42");
        list.push(b2);

        let results = list.search("foo");
        assert_eq!(results.len(), 1);
    }

    #[test]
    fn test_block_markdown_export() {
        let mut block = Block::new("echo test");
        block.append_stdout("test output");
        block.complete(0, Duration::from_secs(1));
        let md = block.to_markdown();
        assert!(md.contains("```bash"));
        assert!(md.contains("echo test"));
        assert!(md.contains("test output"));
    }
}
