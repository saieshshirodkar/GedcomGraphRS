use crate::core::node_base::NodeId;
use crate::engine::animator::Animator;

impl Animator {
    pub(crate) fn set_node_group(&mut self, nid: NodeId, gid: Option<u32>) {
        match nid {
            NodeId::Person(i) => {
                if let Some(p) = self.persons.get_mut(i as usize) {
                    p.base.group = gid;
                }
            }
            NodeId::Family(i) => {
                if let Some(f) = self.families.get_mut(i as usize) {
                    f.base.group = gid;
                }
            }
        }
    }

    pub(crate) fn set_node_youth(&mut self, nid: NodeId, youth: Option<u32>) {
        match nid {
            NodeId::Person(i) => {
                if let Some(p) = self.persons.get_mut(i as usize) {
                    p.base.youth = youth;
                }
            }
            NodeId::Family(i) => {
                if let Some(f) = self.families.get_mut(i as usize) {
                    f.base.youth = youth;
                }
            }
        }
    }

    pub(crate) fn set_node_union(&mut self, nid: NodeId, union: Option<u32>) {
        match nid {
            NodeId::Person(i) => {
                if let Some(p) = self.persons.get_mut(i as usize) {
                    p.base.union = union;
                }
            }
            NodeId::Family(i) => {
                if let Some(f) = self.families.get_mut(i as usize) {
                    f.base.union = union;
                }
            }
        }
    }

    pub(crate) fn set_node_prev(&mut self, nid: NodeId, prev: Option<NodeId>) {
        match nid {
            NodeId::Person(i) => {
                if let Some(p) = self.persons.get_mut(i as usize) {
                    p.base.prev = prev;
                }
            }
            NodeId::Family(i) => {
                if let Some(f) = self.families.get_mut(i as usize) {
                    f.base.prev = prev;
                }
            }
        }
    }

    pub(crate) fn set_node_next(&mut self, nid: NodeId, next: Option<NodeId>) {
        match nid {
            NodeId::Person(i) => {
                if let Some(p) = self.persons.get_mut(i as usize) {
                    p.base.next = next;
                }
            }
            NodeId::Family(i) => {
                if let Some(f) = self.families.get_mut(i as usize) {
                    f.base.next = next;
                }
            }
        }
    }
}
