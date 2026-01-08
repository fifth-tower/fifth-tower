use std::collections::HashMap;

use crate::TreeNode;

pub fn list_to_tree<T>(nodes: Vec<T>) -> T
where
    T: TreeNode,
{
    let mut dict_map: HashMap<String, T> = nodes
        .iter()
        .map(|node| (node.get_code().clone(), node.clone()))
        .collect();

    nodes.iter().for_each(|node| {
        if let Some(parent_code) = &node.get_parent_code() {
            if let (Some(child), Some(parent)) = (
                dict_map.get(node.get_code()).cloned(),
                dict_map.get_mut(parent_code),
            ) {
                parent.add_child(child);
                dict_map.remove(node.get_code());
            }
        }
    });

    let children = dict_map.values().cloned().collect();
    T::to_root(children)
}
