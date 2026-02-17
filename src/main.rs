use std::collections::HashMap;
use std::io::Write;
use std::{fmt::Debug, iter::repeat_n, num::ParseIntError};

#[derive(Debug)]
enum Error {
    Io(std::io::Error),
    Parse(ParseIntError),
    NoUi,
    NoMove,
    RuleErr,
    BitNoRecognized,
    Format,
    OutOfRange,
    ThereIsNoOptimalMove,
    ItIsNotPossibleToConvert,
}
#[derive(Copy, Clone, PartialEq, Eq)]
enum DrawGameSymbols {
    Empty,
    Separator,
    Spacer,
    NumCol,
    NumRow,
    Changeable,
    X,
    O,
}
impl DrawGameSymbols {
    fn to_char(self, row: usize, col: usize) -> char {
        match self {
            DrawGameSymbols::Empty => ' ',
            DrawGameSymbols::NumCol => char::from_digit((col / 2) as u32, 10).unwrap_or('?'),
            DrawGameSymbols::NumRow => char::from_digit((row / 2) as u32, 10).unwrap_or('?'),
            DrawGameSymbols::Spacer => '-',
            DrawGameSymbols::Separator => '|',
            DrawGameSymbols::O => 'O',
            DrawGameSymbols::X => 'X',
            _default => '~',
        }
    }
    fn from_board(board: &[Vec<PlayerSymbols>]) -> Vec<Vec<DrawGameSymbols>> {
        board
            .iter()
            .map(|row| row.iter().copied().map(Self::from).collect())
            .collect()
    }
}
impl Debug for DrawGameSymbols {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let line: &str = match self {
            DrawGameSymbols::Empty => "Empty",
            DrawGameSymbols::NumCol => "NumCol",
            DrawGameSymbols::NumRow => "NumRow",
            DrawGameSymbols::Spacer => "Spacer",
            DrawGameSymbols::Separator => "Separator",
            DrawGameSymbols::O => "O",
            DrawGameSymbols::X => "X",
            DrawGameSymbols::Changeable => "Changeable",
        };

        f.write_str(line)
    }
}
impl From<PlayerSymbols> for DrawGameSymbols {
    fn from(value: PlayerSymbols) -> Self {
        match value {
            PlayerSymbols::O => Self::O,
            PlayerSymbols::X => Self::X,
            PlayerSymbols::E => Self::Empty,
        }
    }
}
struct UI {
    input: InputInterface,
    painter: Painter,
}
impl UI {
    fn new(board: &PlayingBoard) -> Self {
        let painter = Painter::new(board);
        Self {
            input: InputInterface {},
            painter: painter,
        }
    }
    fn draw_ui(&self) -> Result<(usize, usize), Error> {
        self.painter.draw_ui(&self.input)
    }
}

struct InputInterface {}
impl InputInterface {
    fn get_input_in_stdin(&self) -> Result<(usize, usize), Error> {
        let mut buffer = String::new();
        std::io::stdin().read_line(&mut buffer).map_err(Error::Io)?;

        let (left, right) = buffer.trim().split_once(':').ok_or(Error::Format)?;

        let col = left.parse::<usize>().map_err(Error::Parse)?;
        let row = right.parse::<usize>().map_err(Error::Parse)?;

        if col == 0 || row == 0 {
            return Err(Error::OutOfRange);
        }

        Ok((row - 1, col - 1))
    }
}
struct Painter {
    template_map: Vec<Vec<DrawGameSymbols>>,
    _dimension: usize,
}
impl Painter {
    fn new(board: &PlayingBoard) -> Self {
        //Создания шаблона для отрисовки поля
        let dimension = board.size * 2 + 2; //Размерность шаблона
        let mut template_map: Vec<Vec<DrawGameSymbols>> =
            vec![vec![DrawGameSymbols::Empty; dimension]; dimension];
        //Создания динамического шаблона
        for i in 0..dimension {
            for j in 0..dimension {
                template_map[i][j] = match (i, j) {
                    (0, 0) => DrawGameSymbols::Empty,
                    (0, j) if j % 2 == 0 => DrawGameSymbols::NumCol,
                    (i, 0) if i % 2 == 0 => DrawGameSymbols::NumRow,
                    (i, j) if i % 2 != 0 => DrawGameSymbols::Spacer,
                    (i, j) if j % 2 != 0 && i % 2 == 0 => DrawGameSymbols::Separator,
                    (i, j) if i % 2 == 0 && j % 2 == 0 => DrawGameSymbols::Changeable,
                    _ => DrawGameSymbols::Empty,
                };
            }
        }
        //Иниц Рисовальщика
        Self {
            template_map: template_map,
            _dimension: dimension,
        }
    }
    fn draw_board(&self, board: &[Vec<DrawGameSymbols>]) {
        println!();
        for (i, row) in self.template_map.iter().enumerate() {
            let row: Vec<DrawGameSymbols> = {
                row.iter()
                    .enumerate()
                    .map(|(j, &x)| {
                        if x == DrawGameSymbols::Changeable {
                            DrawGameSymbols::from(board[i / 2 - 1][j / 2 - 1])
                        } else {
                            x
                        }
                    })
                    .collect()
            };
            let line: String = format!(
                "\t\t{}",
                row.iter()
                    .enumerate()
                    .map(|(j, cell)| cell.clone().to_char(i, j))
                    .collect::<String>()
            );
            println!("{line}");
        }
    }
    fn draw_ui(&self, input: &InputInterface) -> Result<(usize, usize), Error> {
        println!("\n------------------------");
        print!("Введи свой ход в виде y:x -- ");
        std::io::stdout().flush().map_err(Error::Io)?;
        let data = input.get_input_in_stdin();
        println!("------------------------\n");
        data
    }
}
#[derive(Debug, Clone, Copy)]
enum Who {
    Player,
    Computer,
}
#[repr(u8)]
#[derive(Copy, Clone, PartialEq, Eq)]
enum PlayerSymbols {
    E = 2,
    O = 0,
    X = 1,
}
impl TryFrom<PlayerSymbols> for Who {
    type Error = Error;
    fn try_from(value: PlayerSymbols) -> Result<Self, Error> {
        match value {
            PlayerSymbols::O => Ok(Self::Player),
            PlayerSymbols::X => Ok(Self::Computer),
            PlayerSymbols::E => Err(Error::ItIsNotPossibleToConvert),
        }
    }
}
impl Debug for PlayerSymbols {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let line: &str = match self {
            PlayerSymbols::O => "O",
            PlayerSymbols::X => "X",
            PlayerSymbols::E => "Empty",
        };
        f.write_str(line)
    }
}
#[derive(Clone, Debug)]
struct PlayingBoard {
    board: Vec<Vec<PlayerSymbols>>,
    size: usize,
}
#[derive(Debug)]
enum GameStatus {
    Win(Who),
    Draw,
}
impl PlayingBoard {
    fn new(setupnum: usize) -> Self {
        let board: Vec<Vec<PlayerSymbols>> =
            repeat_n(vec![PlayerSymbols::E; setupnum], setupnum).collect();
        PlayingBoard {
            board: board,
            size: setupnum,
        }
    }
    fn check_the_range(&self, x: usize, y: usize) -> bool {
        x < self.size && y < self.size
    }

    fn turn(&mut self, caller: Who, x: usize, y: usize) -> Result<(), Error> {
        if self.check_the_range(x, y) == false {
            todo!()
        }

        let player: PlayerSymbols = match caller {
            Who::Computer => PlayerSymbols::X,
            Who::Player => PlayerSymbols::O,
        };
        if self.is_empty(x, y) {
            if let Some(y) = self.board.get_mut(y) {
                if let Some(x) = y.get_mut(x) {
                    *x = player;
                }
            }
        } else {
            return Err(Error::RuleErr);
        }
        Ok(())
    }
    fn check_win(&self) -> Result<Option<GameStatus>, Error> {
        // Проверка строк
        for row in &self.board {
            let first = row[0];
            if first != PlayerSymbols::E && row.iter().all(|&symbol| symbol == first) {
                return Ok(Some(GameStatus::Win(Who::try_from(first)?)));
            }
        }

        // Проверка колонок
        for col in 0..self.size {
            let first = self.board[0][col];
            if first != PlayerSymbols::E && (0..self.size).all(|row| self.board[row][col] == first)
            {
                return Ok(Some(GameStatus::Win(Who::try_from(first)?)));
            }
        }

        // Главная диагональ
        let first = self.board[0][0];
        if first != PlayerSymbols::E && (0..self.size).all(|i| self.board[i][i] == first) {
            return Ok(Some(GameStatus::Win(Who::try_from(first)?)));
        }

        // Побочная диагональ
        let first = self.board[0][self.size - 1];
        if first != PlayerSymbols::E
            && (0..self.size).all(|i| self.board[i][self.size - 1 - i] == first)
        {
            return Ok(Some(GameStatus::Win(Who::try_from(first)?)));
        }

        // Ничья
        if !self.has_empty_cells() {
            return Ok(Some(GameStatus::Draw));
        }

        Ok(None)
    }
    fn has_empty_cells(&self) -> bool {
        self.board
            .iter()
            .any(|row| row.iter().any(|&cell| cell == PlayerSymbols::E))
    }
    fn is_empty(&self, x: usize, y: usize) -> bool {
        if self.check_the_range(x, y) == false {
            todo!()
        }
        if self.board[y][x] == PlayerSymbols::E {
            true
        } else {
            false
        }
    }
}
trait Player {
    fn call(&self, board: &mut PlayingBoard) -> Result<(), Error>;
}
struct User<'a> {
    UserUI: Option<&'a UI>,
}
impl<'a> Player for User<'a> {
    fn call(&self, board: &mut PlayingBoard) -> Result<(), Error> {
        loop {
            let (x, y) = match self.UserUI.as_ref() {
                Some(ui) => match ui.draw_ui() {
                    Ok(coords) => coords,
                    Err(err) => {
                        println!("Неверный ввод: {:?}. Попробуйте снова.", err);
                        continue;
                    }
                },
                None => return Err(Error::NoUi),
            };

            match board.turn(Who::Player, x, y) {
                Ok(_) => break,
                Err(err) => {
                    println!("Невозможно сделать ход: {:?}. Попробуйте снова.", err);
                    continue;
                }
            };
        }
        Ok(())
    }
}
impl<'a> User<'a> {
    fn new(ui: Option<&'a UI>) -> Self {
        Self { UserUI: ui }
    }
}

#[derive(Debug, Clone)]
struct BitBoard {
    bits: u64,
    size: u8,
}

#[derive(Debug, Clone)]
struct Node {
    board: BitBoard, //as u32
    player: Who,     //as bool
    score: i8,       //-10 -min, 0 - draw, 10 - max
    parent: usize,
    children: Vec<Node>,
}
impl Node {
    fn new_elementary(player: Who, board: PlayingBoard) -> Self {
        let mut tmp_board: u64 = 0;

        for i in 0..board.board.len() {
            for j in 0..board.board.len() {
                let bit_tmp = (board.board[i][j] as u64) & 0b11;
                tmp_board |= bit_tmp << ((i * board.board.len() + j) * 2);
            }
        }

        Self {
            board: BitBoard {
                bits: tmp_board,
                size: board.size as u8,
            },
            player: player,
            score: 0,
            parent: 0,
            children: Vec::new(),
        }
    }
    fn new(player: Who, board: u64, size: u8) -> Self {
        Self {
            board: BitBoard {
                bits: board,
                size: size,
            },
            player: player,
            score: 0,
            parent: 0,
            children: Vec::new(),
        }
    }
    fn set(&mut self, x: usize, y: usize) {
        let value = match self.player {
            Who::Player => PlayerSymbols::O,
            Who::Computer => PlayerSymbols::X,
        };

        let index = (y * self.board.size as usize + x);
        let shift = index * 2;
        self.board.bits &= !(0b11 << shift);
        self.board.bits |= (value as u64) << shift;
    }
    fn get(&self, x: usize, y: usize) -> Result<PlayerSymbols, Error> {
        let index = (y * self.board.size as usize + x);
        let shift = index * 2;
        let bits = (self.board.bits >> shift) & 0b11;
        match bits {
            0 => Ok(PlayerSymbols::O),
            1 => Ok(PlayerSymbols::X),
            2 => Ok(PlayerSymbols::E),
            _ => Err(Error::BitNoRecognized),
        }
    }

    fn extract_bitboards(&self) -> (u64, u64) {
        let size = self.board.size as usize;
        let mut x_bits = 0u64;
        let mut o_bits = 0u64;

        for i in 0..(size * size) {
            let shift = i * 2;
            let cell = (self.board.bits >> shift) & 0b11;

            match cell {
                0 => o_bits |= 1u64 << i, // O
                1 => x_bits |= 1u64 << i, // X
                _ => {}
            }
        }

        (x_bits, o_bits)
    }

    fn status(&self, patterns: &[u64]) -> Option<GameStatus> {
        let (x_bits, o_bits) = self.extract_bitboards();

        if patterns.iter().any(|&p| x_bits & p == p) {
            return Some(GameStatus::Win(Who::Computer));
        }

        if patterns.iter().any(|&p| o_bits & p == p) {
            return Some(GameStatus::Win(Who::Player));
        }

        let occupied = x_bits | o_bits;
        let cells = (self.board.size as usize) * (self.board.size as usize);
        let full_mask = (1u64 << cells) - 1;

        if occupied == full_mask {
            return Some(GameStatus::Draw);
        }

        None
    }
    fn available_moves(&self) -> Result<Vec<(usize, usize)>, Error> {
        let size = self.board.size as usize;
        let mut moves = Vec::new();
        for x in 0..size {
            for y in 0..size {
                if self.get(x, y)? == PlayerSymbols::E {
                    moves.push((x, y));
                }
            }
        }
        Ok(moves)
    }
}
#[derive(Debug)]
struct GameTree {
    root: Node,
    memo: HashMap<u64, i8>,
    pattern: Vec<u64>,
}
impl GameTree {
    fn make_win_pattern(&mut self, size: usize) {
        let mut patterns: Vec<u64> = Vec::new();

        for row in 0..size {
            let mut p = 0u64;
            for col in 0..size {
                let bit = row * size + col;
                p |= 1u64 << bit;
            }
            patterns.push(p);
        }

        for col in 0..size {
            let mut p = 0u64;
            for row in 0..size {
                let bit = row * size + col;
                p |= 1u64 << bit;
            }
            patterns.push(p);
        }

        let mut p = 0u64;
        for i in 0..size {
            let bit = i * size + i;
            p |= 1u64 << bit;
        }
        patterns.push(p);

        let mut p = 0u64;
        for i in 0..size {
            let bit = i * size + (size - 1 - i);
            p |= 1u64 << bit;
        }
        patterns.push(p);

        self.pattern = patterns;
    }
    fn new(root: Node) -> Self {
        let pat: Vec<u64> = Vec::new();
        Self {
            root,
            memo: HashMap::new(),
            pattern: pat,
        }
    }

    fn minimax(
        &self,
        node: &Node,
        maximizing: bool,
        mut alpha: i8,
        mut beta: i8,
    ) -> Result<(i8, usize), Error> {
        let mut counter = 1;
        if let Some(&val) = self.memo.get(&node.board.bits) {
            return Ok((val, counter));
        }
        //Выход из рекурсии
        match node.status(&self.pattern) {
            Some(GameStatus::Win(winner)) => {
                return match winner {
                    Who::Player => Ok((10, counter)),
                    Who::Computer => Ok((-10, counter)),
                };
            }
            Some(GameStatus::Draw) => return Ok((0, counter)),
            None => {}
        }

        if maximizing {
            let mut max_eval = i8::MIN;
            for (x, y) in node.available_moves()? {
                let mut new_node = node.clone();
                new_node.player = Who::Player;
                new_node.set(x, y);
                let (eval, counter_a) = self.minimax(&new_node, false, alpha, beta)?;
                counter += counter_a;
                max_eval = max_eval.max(eval);
                alpha = alpha.max(eval);
                if beta <= alpha {
                    break;
                }
            }
            Ok((max_eval, counter))
        } else {
            let mut min_eval = i8::MAX;
            for (x, y) in node.available_moves()? {
                let mut new_node = node.clone();
                new_node.player = Who::Computer;
                new_node.set(x, y);
                let (eval, counter_b) = self.minimax(&new_node, true, alpha, beta)?;
                counter += counter_b;
                min_eval = min_eval.min(eval);
                beta = beta.min(eval);
                if beta <= alpha {
                    break;
                }
            }
            Ok((min_eval, counter))
        }
    }

    fn make_best_move(&mut self) -> Result<Option<(usize, usize)>, Error> {
        let mut best_score = i8::MAX;
        let mut move_coords = None;
        let mut total_counter = 0;

        for (x, y) in self.root.available_moves()? {
            let mut new_node = self.root.clone();
            new_node.player = Who::Computer;
            new_node.set(x, y);
            let (score, counter_now) = self.minimax(&new_node, true, i8::MIN, i8::MAX)?;
            total_counter += counter_now;
            if score < best_score {
                best_score = score;
                move_coords = Some((x, y));
            }
        }
        println!("{}", total_counter);
        Ok(move_coords)
    }
}

struct Ai {
    // pattern: Vec<u64>,
}

impl Player for Ai {
    fn call(&self, board: &mut PlayingBoard) -> Result<(), Error> {
        let mut tree = GameTree::new(Node::new_elementary(Who::Computer, board.clone()));
        tree.make_win_pattern(board.size);

        if let Some((x, y)) = tree.make_best_move()? {
            Ok(board.turn(Who::Computer, x, y)?)
        } else {
            Err(Error::ThereIsNoOptimalMove)
        }
    }
}

struct Game {
    ui: UI,
    board: PlayingBoard,
}
impl Game {
    fn new(_size: usize) -> Self {
        let board = PlayingBoard::new(_size);

        Self {
            ui: UI::new(&board),
            board: board,
        }
    }

    fn run(&mut self) -> Result<(), Error> {
        let player = User::new(Some(&self.ui));
        let player2 = Ai {};

        self.ui
            .painter
            .draw_board(&DrawGameSymbols::from_board(&self.board.board));
        while self.board.check_win()?.is_none() {
            player.call(&mut self.board)?;
            self.ui
                .painter
                .draw_board(&DrawGameSymbols::from_board(&self.board.board));
            if self.board.check_win()?.is_some() {
                break;
            }
            player2.call(&mut self.board)?;
            self.ui
                .painter
                .draw_board(&DrawGameSymbols::from_board(&self.board.board));
        }

        println!("{:?}", self.board.check_win());
        Ok(())
    }
}

fn main() {
    let mut game = Game::new(3);
    game.run();
}
