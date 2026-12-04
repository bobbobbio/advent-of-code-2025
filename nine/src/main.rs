use advent::prelude::*;

#[derive(HasParser, Copy, Clone, Debug, PartialEq, Eq, Hash)]
#[parse(sep_by = ",")]
struct Position {
    x: usize,
    y: usize,
}

#[part_one]
fn part_one(input: List<Position, TermWith<NewLine>>) -> usize {
    let mut max_area = 0;
    for (i, a) in input.iter().enumerate() {
        for b in &input[(i + 1)..] {
            let area = (a.x.abs_diff(b.x) + 1) * (a.y.abs_diff(b.y) + 1);
            max_area = std::cmp::max(area, max_area);
        }
    }
    max_area
}

#[derive(PartialEq, Eq, Hash, Clone)]
struct Line {
    start: Position,
    end: Position,
}

impl Line {
    fn leftmost_x(&self) -> usize {
        std::cmp::min(self.start.x, self.end.x)
    }

    fn rightmost_x(&self) -> usize {
        std::cmp::max(self.start.x, self.end.x)
    }

    fn topmost_y(&self) -> usize {
        std::cmp::min(self.start.y, self.end.y)
    }

    fn bottommost_y(&self) -> usize {
        std::cmp::max(self.start.y, self.end.y)
    }

    fn is_vertical(&self) -> bool {
        self.start.x == self.end.x
    }

    fn is_horizontal(&self) -> bool {
        self.start.y == self.end.y
    }

    fn crosses(&self, other: &Self) -> bool {
        if self.is_vertical() && other.is_horizontal() {
            perpendicular_lines_cross(self, other)
        } else if self.is_horizontal() && other.is_vertical() {
            perpendicular_lines_cross(other, self)
        } else {
            false
        }
    }

    fn touching_crosses(&self, other: &Self) -> bool {
        if self.is_vertical() && other.is_horizontal() {
            perpendicular_lines_touching_cross(self, other)
        } else if self.is_horizontal() && other.is_vertical() {
            perpendicular_lines_touching_cross(other, self)
        } else {
            false
        }
    }

    fn contains_point(&self, point: &Position) -> bool {
        if self.is_horizontal() {
            point.y == self.start.y && point.x <= self.rightmost_x() && point.x >= self.leftmost_x()
        } else {
            point.x == self.start.x && point.y <= self.bottommost_y() && point.y >= self.topmost_y()
        }
    }
}

fn perpendicular_lines_cross(vert: &Line, hort: &Line) -> bool {
    vert.start.x > hort.leftmost_x()
        && vert.start.x < hort.rightmost_x()
        && vert.topmost_y() < hort.start.y
        && vert.bottommost_y() > hort.start.y
}

fn perpendicular_lines_touching_cross(vert: &Line, hort: &Line) -> bool {
    vert.start.x >= hort.leftmost_x()
        && vert.start.x <= hort.rightmost_x()
        && vert.topmost_y() <= hort.start.y
        && vert.bottommost_y() >= hort.start.y
}

fn num_line_crosses(line: &Line, lines: &[Line]) -> usize {
    lines.iter().map(|other| line.crosses(other) as usize).sum()
}

fn num_line_touching_crosses(line: &Line, lines: &[Line]) -> usize {
    lines
        .iter()
        .map(|other| line.touching_crosses(other) as usize)
        .sum()
}

#[derive(Debug)]
struct Square {
    top_left: Position,
    bottom_right: Position,
}

impl Square {
    fn new(a: Position, b: Position) -> Self {
        Self {
            top_left: Position {
                x: std::cmp::min(a.x, b.x),
                y: std::cmp::min(a.y, b.y),
            },
            bottom_right: Position {
                x: std::cmp::max(a.x, b.x),
                y: std::cmp::max(a.y, b.y),
            },
        }
    }

    fn top_right(&self) -> Position {
        Position {
            x: self.bottom_right.x,
            y: self.top_left.y,
        }
    }

    fn bottom_left(&self) -> Position {
        Position {
            x: self.top_left.x,
            y: self.bottom_right.y,
        }
    }

    fn left_edge(&self) -> Line {
        Line {
            start: self.top_left,
            end: self.bottom_left(),
        }
    }

    fn right_edge(&self) -> Line {
        Line {
            start: self.top_right(),
            end: self.bottom_right,
        }
    }

    fn top_edge(&self) -> Line {
        Line {
            start: self.top_left,
            end: self.top_right(),
        }
    }

    fn bottom_edge(&self) -> Line {
        Line {
            start: self.bottom_left(),
            end: self.bottom_right,
        }
    }

    fn edges(&self) -> Vec<Line> {
        vec![
            self.left_edge(),
            self.top_edge(),
            self.right_edge(),
            self.bottom_edge(),
        ]
    }

    fn corners(&self) -> Vec<Position> {
        vec![
            self.top_left,
            self.top_right(),
            self.bottom_right,
            self.bottom_left(),
        ]
    }

    fn contains_point_not_on_edge(&self, point: &Position) -> bool {
        point.x < self.bottom_right.x
            && point.x > self.top_left.x
            && point.y < self.bottom_right.y
            && point.y > self.top_left.y
    }
}

fn shape_contains_point(lines: &[Line], point: &Position) -> bool {
    // If the point lies on the edge of the shape, we count it as inside the shape
    if lines.iter().any(|edge| edge.contains_point(point)) {
        return true;
    }

    let ray = Line {
        start: *point,
        end: Position {
            x: usize::MAX,
            y: point.y,
        },
    };

    // if a ray cast from the point crosses the shape an odd number of times, we are inside the
    // shape
    !num_line_touching_crosses(&ray, lines).is_multiple_of(2)
}

fn shape_contains_square(lines: &[Line], square: &Square) -> bool {
    // If any corner of the shape lies within the square, the square is partially outside the
    // shape.
    for line in lines {
        if square.contains_point_not_on_edge(&line.start) {
            return false;
        }
    }

    // If any edge of the square crosses the shape, the square is partially outside the shape
    if square
        .edges()
        .iter()
        .any(|edge| num_line_crosses(edge, lines) > 0)
    {
        return false;
    }

    // If any corner is outside of the shape, the square is partially outside the shape
    if square
        .corners()
        .iter()
        .any(|corner| !shape_contains_point(lines, corner))
    {
        return false;
    }

    true
}

#[part_two]
fn part_two(input: List<Position, TermWith<NewLine>>) -> usize {
    let mut lines = vec![];

    for (a, b) in input.iter().zip(input.iter().skip(1)) {
        lines.push(Line { start: *a, end: *b });
    }
    lines.push(Line {
        start: *input.last().unwrap(),
        end: input[0],
    });

    let mut max_area = 0;
    for (i, a) in input.iter().enumerate() {
        for b in &input[(i + 1)..] {
            let square = Square::new(*a, *b);
            if !shape_contains_square(&lines, &square) {
                continue;
            }
            let area = (a.x.abs_diff(b.x) + 1) * (a.y.abs_diff(b.y) + 1);
            max_area = std::cmp::max(area, max_area);
        }
    }

    max_area
}

harness!(part_1: 4749672288, part_2: 1479665889);
