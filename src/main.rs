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
}
//обособить, сделать часть методов закрытыми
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
    fn from_board(board: &Vec<Vec<PlayerSymbols>>) -> Vec<Vec<DrawGameSymbols>> {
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
//Доделать и нормально прописать инкапсуляцию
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
    fn draw_board(&self, board: &Vec<Vec<DrawGameSymbols>>) {
        println!();
        for (i, row) in self.template_map.iter().enumerate() {
            let row: Vec<DrawGameSymbols> = {
                row.iter()
                    .enumerate()
                    .filter_map(|(j, &x)| {
                        if x == DrawGameSymbols::Changeable {
                            Some(DrawGameSymbols::from(board[i / 2 - 1][j / 2 - 1]))
                        } else {
                            Some(x)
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
    fn get_input_in_stdin(&self) -> Result<(usize, usize), Error> {
        let mut buffer: String = String::new();
        std::io::stdin().read_line(&mut buffer).map_err(Error::Io)?;
        let tmp: Vec<&str> = buffer.trim().split_terminator(':').collect();
        let numtmp: Vec<usize> = tmp
            .iter()
            .map(|x| x.parse::<usize>().map_err(Error::Parse))
            .collect::<Result<_, _>>()?;

        Ok((numtmp[1] - 1, numtmp[0] - 1))
    }
    fn draw_ui(&self) -> Result<(usize, usize), Error> {
        println!("\n------------------------");
        print!("Введи свой ход в виде y:x -- ");
        std::io::stdout().flush().map_err(Error::Io)?;
        let data = self.get_input_in_stdin();
        println!("------------------------\n");
        return data;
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
impl From<PlayerSymbols> for Who {
    fn from(value: PlayerSymbols) -> Self {
        match value {
            PlayerSymbols::O => Self::Player,
            PlayerSymbols::X => Self::Computer,
            PlayerSymbols::E => panic!(),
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
            board: board.clone(),
            size: setupnum,
        }
    }
    fn check_the_range(&self, x: usize, y: usize) -> bool {
        if x < self.size && y < self.size {
            true
        } else {
            false
        }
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
    fn check_win(&self) -> Option<GameStatus> {
        for row in &self.board {
            if row
                .iter()
                .all(|&symbol| symbol == row[0] && symbol != PlayerSymbols::E)
            {
                return Some(GameStatus::Win(Who::from(row[0])));
            }
        }
        for col in 0..self.size {
            let first = self.board[0][col];
            if first != PlayerSymbols::E && (0..self.size).all(|row| self.board[row][col] == first)
            {
                return Some(GameStatus::Win(Who::from(first)));
            }
        }

        let first = self.board[0][0];
        if first != PlayerSymbols::E && (0..self.size).all(|i| self.board[i][i] == first) {
            return Some(GameStatus::Win(Who::from(first)));
        }
        let first = self.board[0][self.size - 1];
        if first != PlayerSymbols::E
            && (0..self.size).all(|i| self.board[i][self.size - 1 - i] == first)
        {
            return Some(GameStatus::Win(Who::from(first)));
        }

        if !self.has_empty_cells() {
            return Some(GameStatus::Draw);
        }

        None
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
    userUi: Option<&'a Painter>,
}
impl<'a> Player for User<'a> {
    fn call(&self, board: &mut PlayingBoard) -> Result<(), Error> {
        loop {
            let (x, y) = match self.userUi.as_ref() {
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
    fn new(ui: Option<&'a Painter>) -> Self {
        Self { userUi: ui }
    }
}

#[derive(Debug, Clone)]
struct Node {
    board: (u64, u8), //as u32
    player: bool,     //as bool
    scope: i8,        //-10 -min, 0 - draw, 10 - max
    parent: usize,
    children: Vec<Node>,
}

impl Node {
    fn new_elementary(player: Who, board: PlayingBoard) -> Self {
        let player = match player {
            Who::Computer => false,
            Who::Player => true,
        };

        let mut tmp_board: u64 = 0;

        for i in 0..board.board.len() {
            for j in 0..board.board.len() {
                let bit_tmp = (board.board[i][j] as u64) & 0b11;
                tmp_board |= bit_tmp << ((i * board.board.len() + j) * 2);
            }
        }

        Self {
            board: (tmp_board, board.size as u8),
            player: player,
            scope: 0,
            parent: 0,
            children: Vec::new(),
        }
    }
    fn new(player: Who, board: u64, size: u8) -> Self {
        let player = match player {
            Who::Computer => false,
            Who::Player => true,
        };
        Self {
            board: (board, size),
            player: player,
            scope: 0,
            parent: 0,
            children: Vec::new(),
        }
    }
    fn set(&mut self, x: usize, y: usize) {
        let value = match self.player {
            true => PlayerSymbols::O,
            false => PlayerSymbols::X,
        };

        let index = (y * self.board.1 as usize + x);
        let shift = index * 2;
        self.board.0 &= !(0b11 << shift);
        self.board.0 |= (value as u64) << shift;
    }
    fn get(&self, x: usize, y: usize) -> PlayerSymbols {
        let index = (y * self.board.1 as usize + x);
        let shift = index * 2;
        let bits = (self.board.0 >> shift) & 0b11;
        match bits {
            0 => PlayerSymbols::O,
            1 => PlayerSymbols::X,
            2 => PlayerSymbols::E,
            _ => unreachable!(),
        }
    }

    fn extract_bitboards(&self) -> (u64, u64) {
        let size = self.board.1 as usize;
        let mut x_bits = 0u64;
        let mut o_bits = 0u64;

        for i in 0..(size * size) {
            let shift = i * 2;
            let cell = (self.board.0 >> shift) & 0b11;

            match cell {
                0 => o_bits |= 1u64 << i, // O
                1 => x_bits |= 1u64 << i, // X
                _ => {}
            }
        }

        (x_bits, o_bits)
    }

    //reworked
    fn status(&self, patterns: &[u64]) -> Option<GameStatus> {
        let (x_bits, o_bits) = self.extract_bitboards();

        if patterns.iter().any(|&p| x_bits & p == p) {
            return Some(GameStatus::Win(Who::Computer));
        }

        if patterns.iter().any(|&p| o_bits & p == p) {
            return Some(GameStatus::Win(Who::Player));
        }

        // Ничья
        let occupied = x_bits | o_bits;
        let cells = (self.board.1 as usize) * (self.board.1 as usize);
        let full_mask = (1u64 << cells) - 1;

        if occupied == full_mask {
            return Some(GameStatus::Draw);
        }

        None
    }

    fn available_moves(&self) -> Vec<(usize, usize)> {
        let size = self.board.1 as usize;
        let mut moves = Vec::new();
        for x in 0..size {
            for y in 0..size {
                if self.get(x, y) == PlayerSymbols::E {
                    moves.push((x, y));
                }
            }
        }
        moves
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

    fn minimax(&self, node: &Node, maximizing: bool, mut alpha: i8, mut beta: i8) -> (i8, usize) {
        let mut counter = 1;
        if let Some(&val) = self.memo.get(&node.board.0) {
            return (val, counter);
        }
        //Выход из рекурсии
        match node.status(&self.pattern) {
            Some(GameStatus::Win(winner)) => {
                return match winner {
                    Who::Player => (10, counter),
                    Who::Computer => (-10, counter),
                };
            }
            Some(GameStatus::Draw) => return (0, counter),
            None => {}
        }

        if maximizing {
            let mut max_eval = i8::MIN;
            for (x, y) in node.available_moves() {
                let mut new_node = node.clone();
                new_node.player = true;
                new_node.set(x, y);
                let (eval, counter_a) = self.minimax(&new_node, false, alpha, beta);
                counter += counter_a;
                max_eval = max_eval.max(eval);
                alpha = alpha.max(eval);
                if beta <= alpha {
                    break;
                }
            }
            (max_eval, counter)
        } else {
            let mut min_eval = i8::MAX;
            for (x, y) in node.available_moves() {
                let mut new_node = node.clone();
                new_node.player = false;
                new_node.set(x, y);
                let (eval, counter_b) = self.minimax(&new_node, true, alpha, beta);
                counter += counter_b;
                min_eval = min_eval.min(eval);
                beta = beta.min(eval);
                if beta <= alpha {
                    break;
                }
            }
            (min_eval, counter)
        }
    }

    fn make_best_move(&mut self) -> Option<(usize, usize)> {
        let mut best_score = i8::MAX;
        let mut move_coords = None;
        let mut total_counter = 0;

        for (x, y) in self.root.available_moves() {
            let mut new_node = self.root.clone();
            new_node.player = false;
            new_node.set(x, y);
            let (score, counter_now) = self.minimax(&new_node, true, i8::MIN, i8::MAX);
            total_counter += counter_now;
            if score < best_score {
                best_score = score;
                move_coords = Some((x, y));
            }
        }
        println!("{}", total_counter);
        move_coords
    }
}

struct Ai {
    // pattern: Vec<u64>,
}

impl Player for Ai {
    fn call(&self, board: &mut PlayingBoard) -> Result<(), Error> {
        let mut tree = GameTree::new(Node::new_elementary(Who::Computer, board.clone()));

        if let Some((x, y)) = tree.make_best_move() {
            Ok(board.turn(Who::Computer, x, y)?)
        } else {
            panic!()
        }
    }
}

struct Game {
    painter: Painter,
    board: PlayingBoard,
}
impl Game {
    fn new(_size: usize) -> Self {
        let board = PlayingBoard::new(_size);

        Self {
            painter: Painter::new(&board),
            board: board,
        }
    }

    fn run(&mut self) {
        let player = User::new(Some(&self.painter));
        let player2 = Ai {};

        self.painter
            .draw_board(&DrawGameSymbols::from_board(&self.board.board));
        while self.board.check_win().is_none() {
            player.call(&mut self.board).unwrap();
            self.painter
                .draw_board(&DrawGameSymbols::from_board(&self.board.board));
            if self.board.check_win().is_some() {
                break;
            }
            player2.call(&mut self.board).unwrap();
            self.painter
                .draw_board(&DrawGameSymbols::from_board(&self.board.board));
        }

        println!("{:?}", self.board.check_win());
    }
}

fn main() {
    let mut game = Game::new(5);
    game.run();
}
