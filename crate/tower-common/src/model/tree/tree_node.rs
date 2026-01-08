pub trait TreeNode: Clone {
    fn get_code(&self) -> &String;
    fn get_parent_code(&self) -> &Option<String>;
    fn add_child(&mut self, child: Self);
    fn to_root(_children: Vec<Self>) -> Self {
        todo!("unsupported operation:to_root")
    }
    fn children(&self) -> &Vec<Self>;
    fn children_mut(&mut self) -> &mut Vec<Self> {
        todo!("unsupported operation:children_mut")
    }

    ///break when vistor return true
    fn visit_mut<F>(&mut self, vistor: &mut F) -> bool
    where
        F: FnMut(&mut Self) -> bool,
    {
        let mut ret = false;
        if vistor(self) {
            return true;
        }
        for node in self.children_mut() {
            ret = node.visit_mut(vistor);
            if ret {
                return true;
            }
        }
        return ret;
    }

    ///break when vistor return true
    fn visit<F>(&self, vistor: &F) -> bool
    where
        F: Fn(&Self) -> bool,
    {
        let mut ret = false;
        if vistor(self) {
            return true;
        }
        for node in self.children() {
            ret = node.visit(vistor);
            if ret {
                return true;
            }
        }
        return ret;
    }
}
