use crate::web::reading::html::writer::Writer;

impl Writer {
    pub(super) fn cell(&mut self, is_head: bool) {
        let Some(table) = self.tables.last_mut() else {
            self.space = true;
            return;
        };
        table.has_heads |= is_head;
        table.cells += 1;
        if table.cells > 1 {
            self.gap = 0;
            self.space = false;
            self.put(" | ");
        }
    }

    pub(super) fn end_row(&mut self) {
        let Some(table) = self.tables.last_mut() else {
            return;
        };
        table.cells = 0;
        let Some(start) = table.row.take() else {
            return;
        };
        let written = self.out.get(start..).unwrap_or_default();
        let kept = written.trim_end_matches(['|', ' ']).len();
        self.out.truncate(start + kept);
        self.gap = 0;
        self.fresh = kept == 0;
        self.new_line(1);
    }
}
