use std::ops::Range;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum VimMode {
    Normal,
    Insert,
    Visual,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum RegisterKind {
    Char,
    Line,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum VimKey {
    Char(char),
    Esc,
    Enter,
    Backspace,
    Delete,
    Left,
    Right,
    Up,
    Down,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct VimSelection {
    pub range: Range<usize>,
    pub reversed: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum VimEffect {
    None,
    Move {
        cursor: usize,
        selection: Option<VimSelection>,
    },
    Edit {
        range: Range<usize>,
        text: String,
        cursor: usize,
    },
    Undo,
    Redo,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Operator {
    Delete,
    Change,
    Yank,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum FindKind {
    Forward,
    ForwardTill,
    Backward,
    BackwardTill,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Pending {
    None,
    G,
    Find(FindKind),
    Replace,
    TextObject { around: bool },
}

#[derive(Clone, Copy)]
struct Motion {
    target: usize,
    inclusive: bool,
    linewise: bool,
}

pub struct VimInput {
    mode: VimMode,
    count: Option<usize>,
    operator: Option<Operator>,
    operator_count: usize,
    pending: Pending,
    visual_anchor: usize,
    visual_line: bool,
    register: String,
    register_kind: RegisterKind,
    last_find: Option<(FindKind, char)>,
}

impl Default for VimInput {
    fn default() -> Self {
        Self::new()
    }
}

impl VimInput {
    pub fn new() -> Self {
        Self {
            mode: VimMode::Insert,
            count: None,
            operator: None,
            operator_count: 1,
            pending: Pending::None,
            visual_anchor: 0,
            visual_line: false,
            register: String::new(),
            register_kind: RegisterKind::Char,
            last_find: None,
        }
    }

    pub fn mode(&self) -> VimMode {
        self.mode
    }

    pub fn register(&self) -> (&str, RegisterKind) {
        (&self.register, self.register_kind)
    }

    pub fn set_insert(&mut self) {
        self.mode = VimMode::Insert;
        self.clear_pending();
        self.visual_line = false;
    }

    pub fn enter_normal(&mut self, text: &str, cursor: usize) -> usize {
        self.mode = VimMode::Normal;
        self.clear_pending();
        self.visual_line = false;
        normalize_normal_cursor(text, cursor)
    }

    pub fn has_pending(&self) -> bool {
        matches!(self.mode, VimMode::Normal | VimMode::Visual)
            && (self.count.is_some()
                || self.operator.is_some()
                || !matches!(self.pending, Pending::None)
                || self.mode == VimMode::Visual)
    }

    fn clear_pending(&mut self) {
        self.count = None;
        self.operator = None;
        self.operator_count = 1;
        self.pending = Pending::None;
    }

    fn set_register(&mut self, text: String, kind: RegisterKind) {
        self.register = text;
        self.register_kind = kind;
    }

    fn take_motion_count(&mut self) -> usize {
        let c = self.count.take().unwrap_or(1);
        self.operator_count.saturating_mul(c).max(1)
    }

    pub fn feed(&mut self, text: &str, cursor: usize, key: VimKey) -> VimEffect {
        if self.mode == VimMode::Insert {
            return VimEffect::None;
        }
        if self.mode == VimMode::Visual {
            return self.feed_visual(text, cursor, key);
        }
        if key == VimKey::Esc {
            let had_pending = self.count.is_some()
                || self.operator.is_some()
                || !matches!(self.pending, Pending::None);
            self.clear_pending();
            if had_pending {
                return VimEffect::None;
            }
            return VimEffect::Move {
                cursor: normalize_normal_cursor(text, cursor),
                selection: None,
            };
        }
        if !matches!(self.pending, Pending::None) {
            return self.feed_pending(text, cursor, key);
        }
        if let VimKey::Char(c) = key {
            if c.is_ascii_digit() && !(c == '0' && self.count.is_none()) {
                let digit = c.to_digit(10).unwrap_or(0) as usize;
                self.count = Some(
                    self.count
                        .unwrap_or(0)
                        .saturating_mul(10)
                        .saturating_add(digit),
                );
                return VimEffect::None;
            }
        }
        self.feed_command(text, cursor, key)
    }

    fn feed_pending(&mut self, text: &str, cursor: usize, key: VimKey) -> VimEffect {
        let pending = self.pending;
        self.pending = Pending::None;
        match pending {
            Pending::Replace => {
                let count = self.count.take().unwrap_or(1);
                let VimKey::Char(ch) = key else {
                    self.clear_pending();
                    return VimEffect::None;
                };
                let (range, ok) = line_range_chars(text, cursor, count);
                if !ok || range.is_empty() {
                    self.clear_pending();
                    return VimEffect::None;
                }
                let replacement = ch.to_string().repeat(count);
                let new_text = replace_range(text, &range, &replacement);
                self.clear_pending();
                VimEffect::Edit {
                    range,
                    text: replacement,
                    cursor: normalize_normal_cursor(&new_text, cursor),
                }
            }
            Pending::Find(kind) => {
                let VimKey::Char(ch) = key else {
                    self.clear_pending();
                    return VimEffect::None;
                };
                let count = self.take_motion_count();
                let Some(target) = find_motion(text, cursor, kind, ch, count) else {
                    self.clear_pending();
                    return VimEffect::None;
                };
                self.last_find = Some((kind, ch));
                let motion = Motion {
                    target,
                    inclusive: true,
                    linewise: false,
                };
                self.finish_motion(text, cursor, motion)
            }
            Pending::G => {
                if key != VimKey::Char('g') {
                    self.clear_pending();
                    return VimEffect::None;
                }
                let count = self.count.take();
                let target = match count {
                    Some(n) if n > 0 => line_start_by_index(text, n - 1),
                    _ => 0,
                };
                self.clear_pending();
                let motion = Motion {
                    target,
                    inclusive: false,
                    linewise: true,
                };
                self.finish_motion(text, cursor, motion)
            }
            Pending::TextObject { around } => {
                let VimKey::Char(ch) = key else {
                    self.clear_pending();
                    return VimEffect::None;
                };
                let op = self.operator.unwrap_or(Operator::Delete);
                let Some((range, kind)) = text_object_range(text, cursor, ch, around) else {
                    self.clear_pending();
                    return VimEffect::None;
                };
                self.clear_pending();
                self.apply_operator_range(text, cursor, op, range, kind)
            }
            Pending::None => VimEffect::None,
        }
    }

    fn feed_command(&mut self, text: &str, cursor: usize, key: VimKey) -> VimEffect {
        let ch = match key {
            VimKey::Char(c) => Some(c),
            _ => None,
        };
        if let Some(c) = ch {
            match c {
                'f' => {
                    self.pending = Pending::Find(FindKind::Forward);
                    return VimEffect::None;
                }
                'F' => {
                    self.pending = Pending::Find(FindKind::Backward);
                    return VimEffect::None;
                }
                't' => {
                    self.pending = Pending::Find(FindKind::ForwardTill);
                    return VimEffect::None;
                }
                'T' => {
                    self.pending = Pending::Find(FindKind::BackwardTill);
                    return VimEffect::None;
                }
                'g' => {
                    self.pending = Pending::G;
                    return VimEffect::None;
                }
                'r' if self.operator.is_none() => {
                    self.pending = Pending::Replace;
                    return VimEffect::None;
                }
                'i' | 'a' if self.operator.is_some() => {
                    self.pending = Pending::TextObject { around: c == 'a' };
                    return VimEffect::None;
                }
                _ => {}
            }
        }
        if self.operator.is_none() {
            if let Some(c) = ch {
                let op = match c {
                    'd' => Some(Operator::Delete),
                    'c' => Some(Operator::Change),
                    'y' => Some(Operator::Yank),
                    _ => None,
                };
                if let Some(op) = op {
                    let count = self.count.take().unwrap_or(1);
                    self.operator = Some(op);
                    self.operator_count = count;
                    return VimEffect::None;
                }
            }
        }
        if let Some(op) = self.operator {
            let same_op = matches!(
                (op, ch),
                (Operator::Delete, Some('d'))
                    | (Operator::Change, Some('c'))
                    | (Operator::Yank, Some('y'))
            );
            let count = self.take_motion_count();
            if same_op {
                let line = line_index_of(text, cursor);
                let target_line = match op {
                    Operator::Change => line,
                    _ => last_line_for_count(text, line, count),
                };
                let kind = RegisterKind::Line;
                let range = if op == Operator::Change {
                    let start = line_start_by_index(text, line);
                    let end_line = last_line_for_count(text, line, count);
                    start..line_end_by_index(text, end_line)
                } else {
                    linewise_range(text, line, target_line)
                };
                self.clear_pending();
                return self.apply_operator_range(text, cursor, op, range, kind);
            }
            let motion = if op == Operator::Change && matches!(key, VimKey::Char('w' | 'W')) {
                let big = key == VimKey::Char('W');
                Some(Motion {
                    target: word_end(text, cursor, count, big),
                    inclusive: true,
                    linewise: false,
                })
            } else {
                self.motion_for(text, cursor, key, Some(op), count)
            };
            let Some(motion) = motion else {
                self.clear_pending();
                return VimEffect::None;
            };
            self.clear_pending();
            return self.apply_operator_motion(text, cursor, op, motion);
        }
        if let Some(c) = ch {
            if let Some(effect) = self.feed_insert_command(text, cursor, c) {
                self.clear_pending();
                return effect;
            }
        }
        let count = self.count.take().unwrap_or(1);
        let motion_key = match key {
            VimKey::Left => Some('h'),
            VimKey::Right => Some('l'),
            VimKey::Up => Some('k'),
            VimKey::Down => Some('j'),
            VimKey::Backspace => Some('h'),
            _ => ch,
        };
        if let Some(c) = motion_key {
            match c {
                'v' => {
                    self.mode = VimMode::Visual;
                    self.visual_anchor = cursor;
                    self.visual_line = false;
                    self.count = None;
                    return VimEffect::Move {
                        cursor,
                        selection: self.visual_selection(text, cursor),
                    };
                }
                'V' => {
                    self.mode = VimMode::Visual;
                    self.visual_anchor = cursor;
                    self.visual_line = true;
                    self.count = None;
                    return VimEffect::Move {
                        cursor,
                        selection: self.visual_selection(text, cursor),
                    };
                }
                'u' => {
                    self.clear_pending();
                    return VimEffect::Undo;
                }
                'x' => {
                    let (range, ok) = line_range_chars(text, cursor, count);
                    if !ok || range.is_empty() {
                        self.clear_pending();
                        return VimEffect::None;
                    }
                    let yanked = text.get(range.clone()).unwrap_or("").to_string();
                    let new_text = replace_range(text, &range, "");
                    self.set_register(yanked, RegisterKind::Char);
                    self.clear_pending();
                    return VimEffect::Edit {
                        range,
                        text: String::new(),
                        cursor: normalize_normal_cursor(&new_text, cursor),
                    };
                }
                'X' => {
                    let start = step_back_chars(text, cursor, count);
                    let range = start..cursor;
                    if range.is_empty() {
                        self.clear_pending();
                        return VimEffect::None;
                    }
                    let yanked = text.get(range.clone()).unwrap_or("").to_string();
                    let new_text = replace_range(text, &range, "");
                    self.set_register(yanked, RegisterKind::Char);
                    self.clear_pending();
                    return VimEffect::Edit {
                        range,
                        text: String::new(),
                        cursor: normalize_normal_cursor(&new_text, start),
                    };
                }
                'D' => {
                    let end = line_end(text, cursor);
                    let range = cursor..end;
                    self.set_register(
                        text.get(range.clone()).unwrap_or("").to_string(),
                        RegisterKind::Char,
                    );
                    self.clear_pending();
                    if range.is_empty() {
                        return VimEffect::None;
                    }
                    let new_text = replace_range(text, &range, "");
                    return VimEffect::Edit {
                        range,
                        text: String::new(),
                        cursor: normalize_normal_cursor(&new_text, cursor),
                    };
                }
                'C' => {
                    let end = line_end(text, cursor);
                    let range = cursor..end;
                    self.set_register(
                        text.get(range.clone()).unwrap_or("").to_string(),
                        RegisterKind::Char,
                    );
                    self.mode = VimMode::Insert;
                    self.clear_pending();
                    return VimEffect::Edit {
                        range,
                        text: String::new(),
                        cursor,
                    };
                }
                'Y' => {
                    let start = line_start(text, cursor);
                    let end = line_end(text, cursor);
                    self.set_register(
                        text.get(start..end).unwrap_or("").to_string(),
                        RegisterKind::Line,
                    );
                    self.clear_pending();
                    return VimEffect::Move {
                        cursor,
                        selection: None,
                    };
                }
                'p' | 'P' => {
                    let before = c == 'P';
                    return self.paste(text, cursor, before, count);
                }
                '~' => {
                    let (range, ok) = line_range_chars(text, cursor, count);
                    if !ok || range.is_empty() {
                        self.clear_pending();
                        return VimEffect::None;
                    }
                    let original = text.get(range.clone()).unwrap_or("");
                    let toggled: String = original
                        .chars()
                        .flat_map(|ch| {
                            if ch.is_uppercase() {
                                ch.to_lowercase().collect::<Vec<_>>()
                            } else {
                                ch.to_uppercase().collect::<Vec<_>>()
                            }
                        })
                        .collect();
                    let new_text = replace_range(text, &range, &toggled);
                    let end = range.start + toggled.len();
                    self.clear_pending();
                    return VimEffect::Edit {
                        range,
                        text: toggled,
                        cursor: normalize_normal_cursor(&new_text, end),
                    };
                }
                ';' | ',' => {
                    let Some((kind, target_ch)) = self.last_find else {
                        self.clear_pending();
                        return VimEffect::None;
                    };
                    let kind = if c == ',' { reverse_find(kind) } else { kind };
                    let Some(target) = find_motion(text, cursor, kind, target_ch, count) else {
                        self.clear_pending();
                        return VimEffect::None;
                    };
                    self.clear_pending();
                    return VimEffect::Move {
                        cursor: target,
                        selection: None,
                    };
                }
                _ => {}
            }
        }
        if let Some(motion) = self.motion_for(text, cursor, key, None, count) {
            self.clear_pending();
            return VimEffect::Move {
                cursor: motion.target,
                selection: None,
            };
        }
        if key == VimKey::Enter {
            self.clear_pending();
            return VimEffect::None;
        }
        if key == VimKey::Delete {
            let (range, ok) = line_range_chars(text, cursor, count);
            if ok && !range.is_empty() {
                let yanked = text.get(range.clone()).unwrap_or("").to_string();
                self.set_register(yanked, RegisterKind::Char);
                let new_text = replace_range(text, &range, "");
                self.clear_pending();
                return VimEffect::Edit {
                    range,
                    text: String::new(),
                    cursor: normalize_normal_cursor(&new_text, cursor),
                };
            }
        }
        self.clear_pending();
        VimEffect::None
    }

    fn feed_insert_command(&mut self, text: &str, cursor: usize, c: char) -> Option<VimEffect> {
        match c {
            'i' => {
                self.mode = VimMode::Insert;
                Some(VimEffect::Move {
                    cursor,
                    selection: None,
                })
            }
            'a' => {
                self.mode = VimMode::Insert;
                let end = line_end(text, cursor);
                let target = if cursor < end {
                    next_char(text, cursor)
                } else {
                    cursor
                };
                Some(VimEffect::Move {
                    cursor: target,
                    selection: None,
                })
            }
            'I' => {
                self.mode = VimMode::Insert;
                let start = line_start(text, cursor);
                let end = line_end(text, cursor);
                let mut p = start;
                while p < end && matches!(char_at(text, p), Some(' ' | '\t')) {
                    p = next_char(text, p);
                }
                Some(VimEffect::Move {
                    cursor: p,
                    selection: None,
                })
            }
            'A' => {
                self.mode = VimMode::Insert;
                Some(VimEffect::Move {
                    cursor: line_end(text, cursor),
                    selection: None,
                })
            }
            'o' => {
                let at = line_end(text, cursor);
                let new_text = replace_range(text, &(at..at), "\n");
                let new_cursor = at + 1;
                self.mode = VimMode::Insert;
                Some(VimEffect::Edit {
                    range: at..at,
                    text: "\n".to_string(),
                    cursor: normalize_insert_cursor(&new_text, new_cursor),
                })
            }
            'O' => {
                let at = line_start(text, cursor);
                self.mode = VimMode::Insert;
                Some(VimEffect::Edit {
                    range: at..at,
                    text: "\n".to_string(),
                    cursor: at,
                })
            }
            's' => {
                let count = self.count.take().unwrap_or(1);
                let (range, ok) = line_range_chars(text, cursor, count);
                let range = if ok { range } else { cursor..cursor };
                self.set_register(
                    text.get(range.clone()).unwrap_or("").to_string(),
                    RegisterKind::Char,
                );
                self.mode = VimMode::Insert;
                Some(VimEffect::Edit {
                    range,
                    text: String::new(),
                    cursor,
                })
            }
            'S' => {
                let count = self.count.take().unwrap_or(1);
                let start = line_start(text, cursor);
                let end_line = last_line_for_count(text, line_index_of(text, cursor), count);
                let end = line_end_by_index(text, end_line);
                let range = start..end;
                self.set_register(
                    text.get(range.clone()).unwrap_or("").to_string(),
                    RegisterKind::Line,
                );
                self.mode = VimMode::Insert;
                Some(VimEffect::Edit {
                    range,
                    text: String::new(),
                    cursor: start,
                })
            }
            _ => None,
        }
    }

    fn finish_motion(&mut self, text: &str, cursor: usize, motion: Motion) -> VimEffect {
        if let Some(op) = self.operator.take() {
            self.apply_operator_motion(text, cursor, op, motion)
        } else {
            self.count = None;
            VimEffect::Move {
                cursor: motion.target,
                selection: None,
            }
        }
    }

    fn motion_for(
        &mut self,
        text: &str,
        cursor: usize,
        key: VimKey,
        _operator: Option<Operator>,
        count: usize,
    ) -> Option<Motion> {
        let ch = match key {
            VimKey::Char(c) => Some(c),
            VimKey::Left => Some('h'),
            VimKey::Right => Some('l'),
            VimKey::Up => Some('k'),
            VimKey::Down => Some('j'),
            VimKey::Backspace => Some('h'),
            _ => None,
        }?;
        let line_start_pos = line_start(text, cursor);
        match ch {
            'h' | 'H' => Some(Motion {
                target: step_back_chars(text, cursor, count),
                inclusive: false,
                linewise: false,
            }),
            'l' | 'L' => Some(Motion {
                target: step_forward_line(text, cursor, count),
                inclusive: false,
                linewise: false,
            }),
            'j' | 'J' => Some(Motion {
                target: move_line_down(text, cursor, count),
                inclusive: false,
                linewise: true,
            }),
            'k' | 'K' => Some(Motion {
                target: move_line_up(text, cursor, count),
                inclusive: false,
                linewise: true,
            }),
            'w' => Some(Motion {
                target: word_forward(text, cursor, count, false),
                inclusive: false,
                linewise: false,
            }),
            'W' => Some(Motion {
                target: word_forward(text, cursor, count, true),
                inclusive: false,
                linewise: false,
            }),
            'b' => Some(Motion {
                target: word_backward(text, cursor, count, false),
                inclusive: false,
                linewise: false,
            }),
            'B' => Some(Motion {
                target: word_backward(text, cursor, count, true),
                inclusive: false,
                linewise: false,
            }),
            'e' => Some(Motion {
                target: word_end(text, cursor, count, false),
                inclusive: true,
                linewise: false,
            }),
            'E' => Some(Motion {
                target: word_end(text, cursor, count, true),
                inclusive: true,
                linewise: false,
            }),
            '0' => Some(Motion {
                target: line_start_pos,
                inclusive: false,
                linewise: false,
            }),
            '^' => Some(Motion {
                target: first_non_blank(text, cursor),
                inclusive: false,
                linewise: false,
            }),
            '$' => Some(Motion {
                target: line_last_char(text, cursor),
                inclusive: true,
                linewise: false,
            }),
            'G' => {
                let target = if count > 1 {
                    line_start_by_index(text, count - 1)
                } else {
                    last_line_start(text)
                };
                Some(Motion {
                    target,
                    inclusive: false,
                    linewise: true,
                })
            }
            '%' => bracket_match(text, cursor).map(|target| Motion {
                target,
                inclusive: true,
                linewise: false,
            }),
            _ => None,
        }
    }

    fn apply_operator_motion(
        &mut self,
        text: &str,
        cursor: usize,
        op: Operator,
        motion: Motion,
    ) -> VimEffect {
        let (range, kind) = if motion.linewise {
            let a = line_index_of(text, cursor);
            let b = line_index_of(text, motion.target);
            let first = a.min(b);
            let last = a.max(b);
            (linewise_range(text, first, last), RegisterKind::Line)
        } else {
            let (start, end) = if motion.target >= cursor {
                let mut end = motion.target;
                if motion.inclusive {
                    end = next_char(text, end);
                }
                (cursor, end)
            } else {
                (motion.target, cursor)
            };
            (start..end, RegisterKind::Char)
        };
        self.apply_operator_range(text, cursor, op, range, kind)
    }

    fn apply_operator_range(
        &mut self,
        text: &str,
        cursor: usize,
        op: Operator,
        range: Range<usize>,
        kind: RegisterKind,
    ) -> VimEffect {
        if range.is_empty() {
            return VimEffect::None;
        }
        let slice = text.get(range.clone()).unwrap_or("").to_string();
        let register_text = match kind {
            RegisterKind::Char => slice,
            RegisterKind::Line => trim_linewise(&slice),
        };
        match op {
            Operator::Yank => {
                self.set_register(register_text, kind);
                VimEffect::Move {
                    cursor,
                    selection: None,
                }
            }
            Operator::Delete => {
                self.set_register(register_text, kind);
                let new_text = replace_range(text, &range, "");
                VimEffect::Edit {
                    range: range.clone(),
                    text: String::new(),
                    cursor: normalize_normal_cursor(&new_text, range.start),
                }
            }
            Operator::Change => {
                self.set_register(register_text, kind);
                self.mode = VimMode::Insert;
                VimEffect::Edit {
                    range: range.clone(),
                    text: String::new(),
                    cursor: range.start,
                }
            }
        }
    }

    fn paste(&mut self, text: &str, cursor: usize, before: bool, count: usize) -> VimEffect {
        let register = self.register.clone();
        if register.is_empty() {
            self.clear_pending();
            return VimEffect::None;
        }
        let (range, replacement, new_cursor) = match self.register_kind {
            RegisterKind::Line => {
                let mut lines = Vec::new();
                for _ in 0..count.max(1) {
                    lines.push(register.as_str());
                }
                let lines = lines.join("\n");
                if before {
                    let at = line_start(text, cursor);
                    (
                        at..at,
                        format!("{lines}\n"),
                        at,
                    )
                } else {
                    let end = line_end(text, cursor);
                    if end < text.len() {
                        let at = end + 1;
                        (at..at, format!("{lines}\n"), at)
                    } else {
                        let at = text.len();
                        (at..at, format!("\n{lines}"), at + 1)
                    }
                }
            }
            RegisterKind::Char => {
                let replacement = register.repeat(count.max(1));
                let at = if before {
                    cursor
                } else if cursor < text.len() && char_at(text, cursor) != Some('\n') {
                    next_char(text, cursor)
                } else {
                    cursor
                };
                let last_len = replacement
                    .chars()
                    .next_back()
                    .map(|c| c.len_utf8())
                    .unwrap_or(0);
                (
                    at..at,
                    replacement.clone(),
                    at + replacement.len().saturating_sub(last_len),
                )
            }
        };
        let new_text = replace_range(text, &range, &replacement);
        self.clear_pending();
        VimEffect::Edit {
            range,
            text: replacement,
            cursor: normalize_normal_cursor(&new_text, new_cursor),
        }
    }

    fn feed_visual(&mut self, text: &str, cursor: usize, key: VimKey) -> VimEffect {
        if key == VimKey::Esc {
            self.mode = VimMode::Normal;
            self.clear_pending();
            self.visual_line = false;
            return VimEffect::Move {
                cursor: normalize_normal_cursor(text, cursor),
                selection: None,
            };
        }
        if let VimKey::Char(c) = key {
            if c.is_ascii_digit() && !(c == '0' && self.count.is_none()) {
                let digit = c.to_digit(10).unwrap_or(0) as usize;
                self.count = Some(
                    self.count
                        .unwrap_or(0)
                        .saturating_mul(10)
                        .saturating_add(digit),
                );
                return VimEffect::None;
            }
        }
        if !matches!(self.pending, Pending::None) {
            let effect = self.feed_pending(text, cursor, key);
            if self.mode == VimMode::Visual {
                if let VimEffect::Move { cursor, .. } = effect {
                    return VimEffect::Move {
                        cursor,
                        selection: self.visual_selection(text, cursor),
                    };
                }
            }
            return effect;
        }
        if let VimKey::Char(c) = key {
            match c {
                'v' => {
                    if self.visual_line {
                        self.visual_line = false;
                        return VimEffect::Move {
                            cursor,
                            selection: self.visual_selection(text, cursor),
                        };
                    }
                    self.mode = VimMode::Normal;
                    self.clear_pending();
                    return VimEffect::Move {
                        cursor: normalize_normal_cursor(text, cursor),
                        selection: None,
                    };
                }
                'V' => {
                    if self.visual_line {
                        self.mode = VimMode::Normal;
                        self.clear_pending();
                        return VimEffect::Move {
                            cursor: normalize_normal_cursor(text, cursor),
                            selection: None,
                        };
                    }
                    self.visual_line = true;
                    return VimEffect::Move {
                        cursor,
                        selection: self.visual_selection(text, cursor),
                    };
                }
                'd' | 'x' | 'c' | 's' | 'y' => {
                    let op = match c {
                        'd' | 'x' => Operator::Delete,
                        'c' | 's' => Operator::Change,
                        _ => Operator::Yank,
                    };
                    let range = if self.visual_line {
                        let a = line_index_of(text, self.visual_anchor);
                        let b = line_index_of(text, cursor);
                        linewise_range(text, a.min(b), a.max(b))
                    } else {
                        let a = self.visual_anchor;
                        let lo = a.min(cursor);
                        let hi_pos = a.max(cursor);
                        let hi = if hi_pos < text.len() {
                            next_char(text, hi_pos)
                        } else {
                            hi_pos
                        };
                        lo..hi
                    };
                    let kind = if self.visual_line {
                        RegisterKind::Line
                    } else {
                        RegisterKind::Char
                    };
                    self.mode = VimMode::Normal;
                    let mut effect = self.apply_operator_range(text, cursor, op, range.clone(), kind);
                    if op == Operator::Yank {
                        effect = VimEffect::Move {
                            cursor: normalize_normal_cursor(text, range.start),
                            selection: None,
                        };
                    }
                    self.visual_line = false;
                    return effect;
                }
                'p' | 'P' => {
                    if self.register.is_empty() {
                        return VimEffect::None;
                    }
                    let range = if self.visual_line {
                        let a = line_index_of(text, self.visual_anchor);
                        let b = line_index_of(text, cursor);
                        linewise_range(text, a.min(b), a.max(b))
                    } else {
                        let a = self.visual_anchor;
                        let lo = a.min(cursor);
                        let hi_pos = a.max(cursor);
                        let hi = if hi_pos < text.len() {
                            next_char(text, hi_pos)
                        } else {
                            hi_pos
                        };
                        lo..hi
                    };
                    let replacement = match self.register_kind {
                        RegisterKind::Char => self.register.clone(),
                        RegisterKind::Line => format!("{}\n", self.register),
                    };
                    let new_text = replace_range(text, &range, &replacement);
                    let last_len = replacement
                        .chars()
                        .next_back()
                        .map(|c| c.len_utf8())
                        .unwrap_or(0);
                    let new_cursor = range.start + replacement.len().saturating_sub(last_len);
                    self.mode = VimMode::Normal;
                    self.clear_pending();
                    self.visual_line = false;
                    return VimEffect::Edit {
                        range,
                        text: replacement,
                        cursor: normalize_normal_cursor(&new_text, new_cursor),
                    };
                }
                'g' => {
                    self.pending = Pending::G;
                    return VimEffect::None;
                }
                'f' => {
                    self.pending = Pending::Find(FindKind::Forward);
                    return VimEffect::None;
                }
                'F' => {
                    self.pending = Pending::Find(FindKind::Backward);
                    return VimEffect::None;
                }
                't' => {
                    self.pending = Pending::Find(FindKind::ForwardTill);
                    return VimEffect::None;
                }
                'T' => {
                    self.pending = Pending::Find(FindKind::BackwardTill);
                    return VimEffect::None;
                }
                'i' | 'a' if self.operator.is_some() => {
                    self.pending = Pending::TextObject { around: c == 'a' };
                    return VimEffect::None;
                }
                _ => {}
            }
        }
        let count = self.count.take().unwrap_or(1);
        let motion = self.motion_for(text, cursor, key, None, count);
        if let Some(motion) = motion {
            self.count = None;
            return VimEffect::Move {
                cursor: motion.target,
                selection: self.visual_selection(text, motion.target),
            };
        }
        VimEffect::None
    }

    fn visual_selection(&self, text: &str, cursor: usize) -> Option<VimSelection> {
        if self.mode != VimMode::Visual {
            return None;
        }
        let anchor = self.visual_anchor;
        if self.visual_line {
            let a = line_index_of(text, anchor);
            let b = line_index_of(text, cursor);
            return Some(VimSelection {
                range: linewise_range(text, a.min(b), a.max(b)),
                reversed: cursor < anchor,
            });
        }
        let lo = anchor.min(cursor);
        let hi_pos = anchor.max(cursor);
        let hi = if hi_pos < text.len() {
            next_char(text, hi_pos)
        } else {
            hi_pos
        };
        Some(VimSelection {
            range: lo..hi.max(lo),
            reversed: cursor < anchor,
        })
    }
}

fn char_at(text: &str, pos: usize) -> Option<char> {
    text.get(pos..)?.chars().next()
}

fn prev_char(text: &str, pos: usize) -> usize {
    let pos = pos.min(text.len());
    text.get(..pos)
        .and_then(|s| s.char_indices().next_back().map(|(i, _)| i))
        .unwrap_or(0)
}

fn next_char(text: &str, pos: usize) -> usize {
    let pos = pos.min(text.len());
    text.get(pos..)
        .and_then(|s| s.chars().next().map(|c| pos + c.len_utf8()))
        .unwrap_or(pos)
}

fn line_start(text: &str, pos: usize) -> usize {
    let pos = pos.min(text.len());
    text.get(..pos)
        .and_then(|s| s.rfind('\n').map(|i| i + 1))
        .unwrap_or(0)
}

fn line_end(text: &str, pos: usize) -> usize {
    let pos = pos.min(text.len());
    text.get(pos..)
        .and_then(|s| s.find('\n').map(|i| pos + i))
        .unwrap_or(text.len())
}

fn line_last_char(text: &str, pos: usize) -> usize {
    let start = line_start(text, pos);
    let end = line_end(text, pos);
    if end > start {
        prev_char(text, end)
    } else {
        start
    }
}

fn first_non_blank(text: &str, pos: usize) -> usize {
    let start = line_start(text, pos);
    let end = line_end(text, pos);
    let mut p = start;
    while p < end && matches!(char_at(text, p), Some(' ' | '\t')) {
        p = next_char(text, p);
    }
    if p < end {
        p
    } else if end > start {
        prev_char(text, end)
    } else {
        start
    }
}

fn line_index_of(text: &str, pos: usize) -> usize {
    let pos = pos.min(text.len());
    text.get(..pos)
        .map(|s| s.bytes().filter(|&b| b == b'\n').count())
        .unwrap_or(0)
}

fn line_start_by_index(text: &str, index: usize) -> usize {
    let mut line = 0usize;
    let mut start = 0usize;
    for (i, b) in text.bytes().enumerate() {
        if line >= index {
            break;
        }
        if b == b'\n' {
            line += 1;
            start = i + 1;
        }
    }
    start
}

fn line_end_by_index(text: &str, index: usize) -> usize {
    let start = line_start_by_index(text, index);
    line_end(text, start)
}

fn line_end_including_newline(text: &str, index: usize) -> usize {
    let end = line_end_by_index(text, index);
    if end < text.len() {
        end + 1
    } else {
        end
    }
}

fn last_line_start(text: &str) -> usize {
    text.rfind('\n').map(|i| i + 1).unwrap_or(0)
}

fn last_line_for_count(text: &str, start_line: usize, count: usize) -> usize {
    let total = line_index_of(text, text.len());
    start_line.saturating_add(count.saturating_sub(1)).min(total)
}

fn linewise_range(text: &str, first: usize, last: usize) -> Range<usize> {
    let mut start = line_start_by_index(text, first);
    let mut end = line_end_including_newline(text, last);
    if end == text.len() && start > 0 && text.as_bytes().get(start - 1) == Some(&b'\n') {
        start -= 1;
        end = text.len();
    }
    start..end
}

fn trim_linewise(slice: &str) -> String {
    let without_tail = slice.strip_suffix('\n').unwrap_or(slice);
    without_tail
        .strip_prefix('\n')
        .unwrap_or(without_tail)
        .to_string()
}

fn replace_range(text: &str, range: &Range<usize>, replacement: &str) -> String {
    let start = range.start.min(text.len());
    let end = range.end.min(text.len()).max(start);
    let mut out = String::with_capacity(text.len() + replacement.len());
    out.push_str(text.get(..start).unwrap_or(""));
    out.push_str(replacement);
    out.push_str(text.get(end..).unwrap_or(""));
    out
}

fn normalize_normal_cursor(text: &str, cursor: usize) -> usize {
    if text.is_empty() {
        return 0;
    }
    let mut p = cursor.min(text.len());
    if p > 0 && !text.is_char_boundary(p) {
        p = prev_char(text, p);
    }
    if p >= text.len() {
        p = prev_char(text, text.len());
    }
    if char_at(text, p) == Some('\n') {
        let start = line_start(text, p);
        if p > start {
            p = prev_char(text, p);
        }
    }
    p
}

fn normalize_insert_cursor(text: &str, cursor: usize) -> usize {
    let mut p = cursor.min(text.len());
    while p > 0 && !text.is_char_boundary(p) {
        p = prev_char(text, p);
    }
    p
}

fn line_range_chars(text: &str, cursor: usize, count: usize) -> (Range<usize>, bool) {
    let end_limit = line_end(text, cursor);
    let mut end = cursor;
    let mut n = 0usize;
    while n < count && end < end_limit {
        let next = next_char(text, end);
        if next == end {
            break;
        }
        end = next;
        n += 1;
    }
    (cursor..end, n == count)
}

fn step_back_chars(text: &str, cursor: usize, count: usize) -> usize {
    let start = line_start(text, cursor);
    let mut p = cursor.min(text.len());
    for _ in 0..count {
        if p <= start {
            break;
        }
        p = prev_char(text, p);
    }
    p
}

fn step_forward_line(text: &str, cursor: usize, count: usize) -> usize {
    let end = line_end(text, cursor);
    let mut p = cursor.min(text.len());
    for _ in 0..count {
        if p >= end {
            break;
        }
        let next = next_char(text, p);
        if next > end {
            break;
        }
        p = next;
    }
    if p == end && end > line_start(text, cursor) {
        prev_char(text, end)
    } else {
        p
    }
}

fn move_line_down(text: &str, cursor: usize, count: usize) -> usize {
    let start = line_start(text, cursor);
    let column = text
        .get(start..cursor.min(text.len()))
        .map(|s| s.chars().count())
        .unwrap_or(0);
    let mut current = start;
    let mut moved = 0usize;
    for _ in 0..count {
        let end = line_end(text, current);
        if end >= text.len() {
            break;
        }
        current = end + 1;
        moved += 1;
    }
    if moved == 0 {
        return cursor;
    }
    let end = line_end(text, current);
    let len_chars = text
        .get(current..end)
        .map(|s| s.chars().count())
        .unwrap_or(0);
    if len_chars == 0 {
        return current;
    }
    let target_col = column.min(len_chars.saturating_sub(1));
    let mut p = current;
    for _ in 0..target_col {
        p = next_char(text, p);
    }
    p
}

fn move_line_up(text: &str, cursor: usize, count: usize) -> usize {
    let start = line_start(text, cursor);
    let column = text
        .get(start..cursor.min(text.len()))
        .map(|s| s.chars().count())
        .unwrap_or(0);
    let mut current = start;
    let mut moved = 0usize;
    for _ in 0..count {
        if current == 0 {
            break;
        }
        let before = current - 1;
        current = line_start(text, before);
        moved += 1;
    }
    if moved == 0 {
        return cursor;
    }
    let end = line_end(text, current);
    let len_chars = text
        .get(current..end)
        .map(|s| s.chars().count())
        .unwrap_or(0);
    if len_chars == 0 {
        return current;
    }
    let target_col = column.min(len_chars.saturating_sub(1));
    let mut p = current;
    for _ in 0..target_col {
        p = next_char(text, p);
    }
    p
}

fn class_of(ch: char, big: bool) -> u8 {
    if ch.is_whitespace() {
        0
    } else if big || ch.is_alphanumeric() || ch == '_' {
        1
    } else {
        2
    }
}

fn word_forward(text: &str, pos: usize, count: usize, big: bool) -> usize {
    let len = text.len();
    let mut p = pos.min(len);
    for _ in 0..count {
        if p >= len {
            break;
        }
        let Some(c) = char_at(text, p) else {
            break;
        };
        let cls = class_of(c, big);
        if cls != 0 {
            while let Some(ch) = char_at(text, p) {
                if class_of(ch, big) != cls {
                    break;
                }
                p = next_char(text, p);
            }
        }
        while let Some(ch) = char_at(text, p) {
            if class_of(ch, big) != 0 {
                break;
            }
            p = next_char(text, p);
        }
    }
    p
}

fn word_backward(text: &str, pos: usize, count: usize, big: bool) -> usize {
    let mut p = pos.min(text.len());
    for _ in 0..count {
        if p == 0 {
            break;
        }
        while p > 0 {
            let prev = prev_char(text, p);
            match char_at(text, prev) {
                Some(ch) if class_of(ch, big) == 0 => p = prev,
                _ => break,
            }
        }
        if p == 0 {
            break;
        }
        let prev = prev_char(text, p);
        let Some(ch) = char_at(text, prev) else {
            break;
        };
        let cls = class_of(ch, big);
        p = prev;
        if cls != 0 {
            while p > 0 {
                let before = prev_char(text, p);
                match char_at(text, before) {
                    Some(c) if class_of(c, big) == cls => p = before,
                    _ => break,
                }
            }
        }
    }
    p
}

fn word_end(text: &str, pos: usize, count: usize, big: bool) -> usize {
    let len = text.len();
    let mut p = pos.min(len);
    for _ in 0..count {
        if p >= len {
            break;
        }
        let mut q = next_char(text, p);
        while q < len {
            match char_at(text, q) {
                Some(ch) if class_of(ch, big) == 0 => q = next_char(text, q),
                _ => break,
            }
        }
        if q >= len {
            break;
        }
        let Some(ch) = char_at(text, q) else {
            break;
        };
        let cls = class_of(ch, big);
        while q < len {
            let next = next_char(text, q);
            if next >= len {
                break;
            }
            match char_at(text, next) {
                Some(c) if class_of(c, big) == cls => q = next,
                _ => break,
            }
        }
        p = q;
    }
    p
}

fn find_motion(
    text: &str,
    cursor: usize,
    kind: FindKind,
    target: char,
    count: usize,
) -> Option<usize> {
    let start = line_start(text, cursor);
    let end = line_end(text, cursor);
    match kind {
        FindKind::Forward | FindKind::ForwardTill => {
            let mut p = cursor.min(end);
            for _ in 0..count.max(1) {
                let mut q = next_char(text, p);
                let mut hit = None;
                while q < end {
                    if char_at(text, q) == Some(target) {
                        hit = Some(q);
                        break;
                    }
                    q = next_char(text, q);
                }
                p = hit?;
            }
            if kind == FindKind::ForwardTill {
                Some(prev_char(text, p).max(cursor))
            } else {
                Some(p)
            }
        }
        FindKind::Backward | FindKind::BackwardTill => {
            let mut p = cursor.min(end);
            for _ in 0..count.max(1) {
                if p <= start {
                    return None;
                }
                let mut q = prev_char(text, p);
                let mut hit = None;
                loop {
                    if char_at(text, q) == Some(target) {
                        hit = Some(q);
                        break;
                    }
                    if q <= start {
                        break;
                    }
                    q = prev_char(text, q);
                }
                p = hit?;
            }
            if kind == FindKind::BackwardTill {
                Some(next_char(text, p).min(cursor))
            } else {
                Some(p)
            }
        }
    }
}

fn reverse_find(kind: FindKind) -> FindKind {
    match kind {
        FindKind::Forward => FindKind::Backward,
        FindKind::ForwardTill => FindKind::BackwardTill,
        FindKind::Backward => FindKind::Forward,
        FindKind::BackwardTill => FindKind::ForwardTill,
    }
}

fn word_object_range(text: &str, cursor: usize, big: bool, around: bool) -> Option<Range<usize>> {
    let ch = char_at(text, cursor)?;
    let cls = class_of(ch, big);
    let mut start = cursor;
    while start > 0 {
        let before = prev_char(text, start);
        match char_at(text, before) {
            Some(c) if class_of(c, big) == cls => start = before,
            _ => break,
        }
    }
    let mut end = cursor;
    while end < text.len() {
        match char_at(text, end) {
            Some(c) if class_of(c, big) == cls => end = next_char(text, end),
            _ => break,
        }
    }
    if around && cls != 0 {
        let mut tail = end;
        while tail < text.len() {
            match char_at(text, tail) {
                Some(c) if class_of(c, big) == 0 => tail = next_char(text, tail),
                _ => break,
            }
        }
        if tail > end {
            end = tail;
        } else {
            let mut head = start;
            while head > 0 {
                let before = prev_char(text, head);
                match char_at(text, before) {
                    Some(c) if class_of(c, big) == 0 => head = before,
                    _ => break,
                }
            }
            start = head;
        }
    }
    Some(start..end)
}

fn quote_object_range(text: &str, cursor: usize, quote: char) -> Option<Range<usize>> {
    let line_s = line_start(text, cursor);
    let line_e = line_end(text, cursor);
    let mut positions = Vec::new();
    let mut p = line_s;
    while p < line_e {
        if char_at(text, p) == Some(quote) {
            positions.push(p);
        }
        p = next_char(text, p);
    }
    let mut i = 0usize;
    while i + 1 < positions.len() {
        let open = positions[i];
        let close = positions[i + 1];
        let inner_start = next_char(text, open);
        if cursor >= inner_start && cursor <= close {
            return Some(inner_start..close);
        }
        i += 2;
    }
    None
}

fn bracket_pair(ch: char) -> Option<(char, char)> {
    match ch {
        '(' | ')' | 'b' => Some(('(', ')')),
        '[' | ']' => Some(('[', ']')),
        '{' | '}' | 'B' => Some(('{', '}')),
        '<' | '>' => Some(('<', '>')),
        _ => None,
    }
}

fn bracket_object_range(text: &str, cursor: usize, ch: char) -> Option<(Range<usize>, Range<usize>)> {
    let (open, close) = bracket_pair(ch)?;
    let mut depth = 0usize;
    let mut p = cursor.min(text.len());
    let mut open_pos = None;
    loop {
        match char_at(text, p) {
            Some(c) if c == close => depth += 1,
            Some(c) if c == open => {
                if depth <= 1 {
                    open_pos = Some(p);
                    break;
                }
                depth -= 1;
            }
            _ => {}
        }
        if p == 0 {
            break;
        }
        p = prev_char(text, p);
    }
    let open_pos = open_pos?;
    let mut depth = 0usize;
    let mut q = open_pos;
    let mut close_pos = None;
    while q < text.len() {
        q = next_char(text, q);
        match char_at(text, q) {
            Some(c) if c == open => depth += 1,
            Some(c) if c == close => {
                if depth == 0 {
                    close_pos = Some(q);
                    break;
                }
                depth -= 1;
            }
            _ => {}
        }
    }
    let close_pos = close_pos?;
    let inner = next_char(text, open_pos)..close_pos;
    let around = open_pos..next_char(text, close_pos);
    Some((inner, around))
}

fn bracket_match(text: &str, cursor: usize) -> Option<usize> {
    let ch = char_at(text, cursor)?;
    match ch {
        '(' | ')' => {}
        '[' | ']' => {}
        '{' | '}' => {}
        _ => return None,
    }
    let (open, close) = bracket_pair(ch)?;
    if ch == open {
        let mut depth = 0usize;
        let mut p = cursor;
        while p < text.len() {
            p = next_char(text, p);
            match char_at(text, p) {
                Some(c) if c == open => depth += 1,
                Some(c) if c == close => {
                    if depth == 0 {
                        return Some(p);
                    }
                    depth -= 1;
                }
                _ => {}
            }
        }
    } else {
        let mut depth = 0usize;
        let mut p = cursor;
        loop {
            if p == 0 {
                break;
            }
            p = prev_char(text, p);
            match char_at(text, p) {
                Some(c) if c == close => depth += 1,
                Some(c) if c == open => {
                    if depth == 0 {
                        return Some(p);
                    }
                    depth -= 1;
                }
                _ => {}
            }
        }
    }
    None
}

fn text_object_range(
    text: &str,
    cursor: usize,
    obj: char,
    around: bool,
) -> Option<(Range<usize>, RegisterKind)> {
    match obj {
        'w' => word_object_range(text, cursor, false, around).map(|r| (r, RegisterKind::Char)),
        'W' => word_object_range(text, cursor, true, around).map(|r| (r, RegisterKind::Char)),
        '"' | '\'' | '`' => {
            quote_object_range(text, cursor, obj).map(|inner| {
                if around {
                    let start = inner.start.saturating_sub(1);
                    let end = (inner.end + 1).min(text.len());
                    (start..end, RegisterKind::Char)
                } else {
                    (inner, RegisterKind::Char)
                }
            })
        }
        '(' | ')' | 'b' | '[' | ']' | '{' | '}' | 'B' | '<' | '>' => {
            let (inner, outer) = bracket_object_range(text, cursor, obj)?;
            Some((
                if around { outer } else { inner },
                RegisterKind::Char,
            ))
        }
        _ => None,
    }
}
