use crate::engine::animator::{Animator, LineRowScratch};
use crate::lines::segments::LineSeg;

impl Animator {
    pub(crate) fn distribute_into(&mut self, back: bool) {
        if self.max_bitmap_size == 0.0 {
            return;
        }
        if back {
            let (lines, persons, families) = (&mut self.back_lines, &self.persons, &self.families);
            for l in lines.iter_mut() {
                l.update(persons, families);
            }
            lines.sort_by(LineSeg::compare);
        } else {
            let (lines, persons, families) = (&mut self.lines, &self.persons, &self.families);
            for l in lines.iter_mut() {
                l.update(persons, families);
            }
            lines.sort_by(LineSeg::compare);
        }
        let rows = if back {
            &mut self.back_rows
        } else {
            &mut self.line_rows
        };
        for r in rows.iter_mut() {
            r.restart_x = 0.0;
            for b in r.buckets.iter_mut() {
                b.clear();
            }
        }
        let maxb = self.max_bitmap_size;
        let mut biggest = self.biggest_path_size;
        let lines: &[LineSeg] = if back { &self.back_lines } else { &self.lines };
        let rows = if back {
            &mut self.back_rows
        } else {
            &mut self.line_rows
        };
        for l in lines {
            let mut row_num = (l.y2 / maxb).floor() as usize;
            if l.y2.is_sign_negative() {
                row_num = 0;
            }
            while row_num >= rows.len() {
                rows.push(LineRowScratch::default());
            }
            let Some(row) = rows.get_mut(row_num) else {
                continue;
            };
            if row.buckets.is_empty() || l.left() > row.restart_x + maxb {
                row.restart_x = l.left();
                row.buckets.push(Vec::new());
            }
            if let Some(last) = row.buckets.last_mut() {
                last.push(*l);
            }
            let path = l.right() - row.restart_x;
            if path > biggest {
                biggest = path;
            }
        }
        self.biggest_path_size = biggest;
        let groups_out = if back {
            &mut self.back_line_groups
        } else {
            &mut self.line_groups
        };
        groups_out.clear();
        let rows = if back {
            &self.back_rows
        } else {
            &self.line_rows
        };
        for r in rows {
            for b in &r.buckets {
                if !b.is_empty() {
                    groups_out.push(b.clone());
                }
            }
        }
    }
}
