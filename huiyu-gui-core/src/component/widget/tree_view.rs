pub struct TreeNode {
    pub label: String,
    pub icon: Option<char>,
    pub is_expanded: bool,
    pub children: Vec<TreeNode>,
}

impl TreeNode {
    pub fn new(label: &str) -> Self {
        Self {
            label: label.to_string(),
            icon: None,
            is_expanded: false,
            children: Vec::new(),
        }
    }

    pub fn with_icon(mut self, icon: char) -> Self {
        self.icon = Some(icon);
        self
    }

    pub fn add_child(&mut self, child: TreeNode) {
        self.children.push(child);
    }

    pub fn expand(&mut self) {
        self.is_expanded = true;
    }

    pub fn collapse(&mut self) {
        self.is_expanded = false;
    }

    pub fn toggle(&mut self) {
        self.is_expanded = !self.is_expanded;
    }
}

pub struct TreeView {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
    pub root_nodes: Vec<TreeNode>,
    selected_node_path: Vec<usize>,
    pub scroll_offset: f32,
    pub indent_width: f32,
    pub row_height: f32,
    pub is_focused: bool,
}

impl TreeView {
    pub fn new(x: f32, y: f32, width: f32, height: f32) -> Self {
        Self {
            x, y, width, height,
            root_nodes: Vec::new(),
            selected_node_path: Vec::new(),
            scroll_offset: 0.0,
            indent_width: 20.0,
            row_height: 25.0,
            is_focused: false,
        }
    }

    pub fn add_root(&mut self, node: TreeNode) {
        self.root_nodes.push(node);
    }

    fn count_visible_nodes(&self) -> usize {
        let mut count = 0;
        for node in &self.root_nodes {
            count += 1 + self.count_visible_children(node);
        }
        count
    }

    fn count_visible_children(&self, node: &TreeNode) -> usize {
        if !node.is_expanded {
            return 0;
        }
        let mut count = 0;
        for child in &node.children {
            count += 1 + self.count_visible_children(child);
        }
        count
    }

    pub fn handle_click(&mut self, mx: f32, my: f32) -> Option<Vec<usize>> {
        if mx < self.x || mx > self.x + self.width || my < self.y || my > self.y + self.height {
            return None;
        }

        let relative_y = my - self.y + self.scroll_offset;
        let row_index = (relative_y / self.row_height) as usize;

        if let Some(path) = self.find_node_at_index(row_index) {
            self.selected_node_path = path.clone();
            return Some(path);
        }

        None
    }

    fn find_node_at_index(&self, target_index: usize) -> Option<Vec<usize>> {
        let mut current_index = 0;
        for (i, node) in self.root_nodes.iter().enumerate() {
            if current_index == target_index {
                return Some(vec![i]);
            }
            current_index += 1;

            if let Some(path) = self.find_child_at_index(node, target_index, &mut current_index, vec![i]) {
                return Some(path);
            }
        }
        None
    }

    fn find_child_at_index(&self, parent: &TreeNode, target_index: usize, current_index: &mut usize, mut path: Vec<usize>) -> Option<Vec<usize>> {
        if !parent.is_expanded {
            return None;
        }

        for (i, child) in parent.children.iter().enumerate() {
            if *current_index == target_index {
                path.push(i);
                return Some(path);
            }
            *current_index += 1;

            path.push(i);
            if let Some(found) = self.find_child_at_index(child, target_index, current_index, path.clone()) {
                return Some(found);
            }
            path.pop();
        }
        None
    }

    pub fn toggle_node(&mut self, path: &[usize]) {
        if let Some(node) = self.get_node_mut(path) {
            node.toggle();
        }
    }

    fn get_node_mut(&mut self, path: &[usize]) -> Option<&mut TreeNode> {
        if path.is_empty() {
            return None;
        }

        let mut node = self.root_nodes.get_mut(path[0])?;
        for &idx in &path[1..] {
            node = node.children.get_mut(idx)?;
        }
        Some(node)
    }

    pub fn clear(&mut self) {
        self.root_nodes.clear();
        self.selected_node_path.clear();
    }
}
