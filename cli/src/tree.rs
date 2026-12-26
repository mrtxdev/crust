use std::collections::BTreeMap;
use termtree::Tree;

use core::archive::EntryInfo;

#[derive(Default)]
struct TreeNode {
    children: BTreeMap<String, TreeNode>,
    file_size: Option<u64>,
}

impl TreeNode {
    fn insert(&mut self, path: &str, compressed_size: u64) {
        let parts: Vec<&str> = path
            .split(['/', '\\'])
            .filter(|p| !p.is_empty() && *p != ".")
            .collect();

        if parts.is_empty() {
            return;
        }

        let mut current = self;
        for (idx, part) in parts.iter().enumerate() {
            let is_last = idx == parts.len() - 1;
            let node = current.children.entry((*part).to_string()).or_default();

            if is_last {
                node.file_size = Some(compressed_size);
            }
            current = node;
        }
    }

    fn into_tree(self, label: String) -> Tree<String> {
        let leaves: Vec<Tree<String>> = self
            .children
            .into_iter()
            .map(|(name, child)| {
                let child_label = match child.file_size {
                    Some(size) => format!("{name} ({size} B)"),
                    None => name,
                };
                child.into_tree(child_label)
            })
            .collect();

        Tree::new(label).with_leaves(leaves)
    }
}

pub fn print_entries_tree(root_label: &str, entries: Vec<EntryInfo>) {
    let mut root = TreeNode::default();
    for entry in entries {
        root.insert(&entry.file_name, entry.compressed_size);
    }

    let tree = root.into_tree(root_label.to_string());
    println!("{tree}");
}
