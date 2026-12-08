use crate::core::node_base::NodeId;
use crate::engine::animator::Animator;

impl Animator {
    pub(crate) fn normalize_origin(&mut self) {
        let mut min_x = f32::INFINITY;
        let mut min_y = f32::INFINITY;
        let mut max_x = f32::NEG_INFINITY;
        let mut max_y = f32::NEG_INFINITY;
        for n in self.nodes.clone() {
            let (x, y, w, h) = (
                self.node_x(n),
                self.node_y(n),
                self.node_width(n),
                self.node_height(n),
            );
            if x < min_x {
                min_x = x;
            }
            if x + w > max_x {
                max_x = x + w;
            }
            if y < min_y {
                min_y = y;
            }
            if y + h > max_y {
                max_y = y + h;
            }
        }
        if min_x == f32::INFINITY {
            self.width = 0.0;
            self.height = 0.0;
            return;
        }
        self.width = max_x - min_x;
        self.height = max_y - min_y;
        let all = self.nodes.clone();
        for n in all {
            match n {
                NodeId::Person(i) => {
                    if let Some(p) = self.persons.get_mut(i as usize) {
                        p.base.x -= min_x;
                        p.base.y -= min_y;
                    }
                }
                NodeId::Family(i) => {
                    if let Some(f) = self.families.get_mut(i as usize) {
                        f.base.x -= min_x;
                        f.base.y -= min_y;
                        let partners = f.partners.clone();
                        for q in partners {
                            if let Some(p) = self.persons.get_mut(q as usize) {
                                p.base.x -= min_x;
                                p.base.y -= min_y;
                            }
                        }
                        if let Some(b) = f.bond.as_mut() {
                            b.x -= min_x;
                            b.y -= min_y;
                        }
                    }
                }
            }
        }
    }

    pub(crate) fn mirror_horizontal(&mut self) {
        let w = self.width;
        for f in &mut self.families {
            f.base.x = w - f.base.x - f.base.w;
        }
        for p in &mut self.persons {
            p.base.x = w - p.base.x - p.base.w;
        }
        for f in &mut self.families {
            if let Some(b) = f.bond.as_mut() {
                b.x = w - b.x - b.w;
            }
        }
    }

    pub(crate) fn update_duplicate_lines(&mut self) {
        let vcalc = self.spacing.vertical_calc;
        let persons = self.persons.clone();
        for d in &mut self.duplicate_lines {
            d.update(&persons, vcalc);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_run_normalizes_to_zero() {
        let mut a = Animator::fresh();
        a.place_nodes();
        assert_eq!((a.width, a.height), (0.0, 0.0));
        assert_eq!(a.biggest_path_size, 0.0);
    }
}
