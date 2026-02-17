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

    fn draw_win(&self, result: GameStatus) {
        println!("\n------------------------");
        match result {
            GameStatus::Win(val) => {
                println!("Победа, игрока - {:?}! ", val)
            }
            GameStatus::Draw => {
                println!("\tНичья!");
            }
        }
        println!("\n------------------------");
    }
}
#[derive(Debug, Clone, Copy)]
enum Who {
    Player,
    Computer,
}
impl Who {
    fn other(self) -> Self {
        match self {
            Who::Player => Who::Computer,
            Who::Computer => Who::Player,
        }
    }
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
            return Err(Error::OutOfRange);
        }

        let player: PlayerSymbols = match caller {
            Who::Computer => PlayerSymbols::X,
            Who::Player => PlayerSymbols::O,
        };
        if self.is_empty(x, y)? {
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
    fn is_empty(&self, x: usize, y: usize) -> Result<bool, Error> {
        if self.check_the_range(x, y) == false {
            return Err(Error::OutOfRange);
        }
        Ok(self.board[y][x] == PlayerSymbols::E)
    }
}
trait Player {
    fn call(&self, board: &mut PlayingBoard) -> Result<(), Error>;
}
struct User<'a> {
    user_ui: Option<&'a UI>,
}
impl<'a> Player for User<'a> {
    fn call(&self, board: &mut PlayingBoard) -> Result<(), Error> {
        loop {
            let (x, y) = match self.user_ui.as_ref() {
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
        Self { user_ui: ui }
    }
}
#[derive(Debug, Clone)]
struct BitBoard {
    bits: u64,
    size: u8,
}
#[derive(Debug)]
struct GameTree {
    board: BitBoard,
    memo: HashMap<u64, i8>,
    pattern: Vec<u64>,
}
impl BitBoard {
    fn from_playing_board(board: &PlayingBoard) -> Self {
        let mut bits = 0u64;
        let size = board.size;
        for y in 0..size {
            for x in 0..size {
                let idx = y * size + x;
                let shift = idx * 2;
                let v = board.board[y][x] as u64;
                bits |= v << shift;
            }
        }
        Self {
            bits,
            size: size as u8,
        }
    }

    fn make_move(&mut self, idx: usize, player: Who) -> u64 {
        let shift = idx * 2;
        let old = (self.bits >> shift) & 0b11;

        self.bits &= !(0b11 << shift);
        self.bits |= match player {
            Who::Player => 0u64,   // O
            Who::Computer => 1u64, // X
        } << shift;

        old
    }

    fn unmake_move(&mut self, idx: usize, old: u64) {
        let shift = idx * 2;
        self.bits &= !(0b11 << shift);
        self.bits |= old << shift;
    }

    fn extract_masks(&self) -> (u64, u64) {
        let cells = (self.size as usize) * (self.size as usize);
        let mut x_bits = 0u64;
        let mut o_bits = 0u64;

        for i in 0..cells {
            let shift = i * 2;
            match (self.bits >> shift) & 0b11 {
                0 => o_bits |= 1 << i,
                1 => x_bits |= 1 << i,
                _ => {}
            }
        }

        (x_bits, o_bits)
    }

    fn empty_mask(&self) -> u64 {
        let cells = (self.size as usize) * (self.size as usize);
        let mut mask = 0u64;

        for i in 0..cells {
            let shift = i * 2;
            if ((self.bits >> shift) & 0b11) == 2 {
                mask |= 1 << i;
            }
        }

        mask
    }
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
    fn status(&self) -> Option<GameStatus> {
        let (x_bits, o_bits) = self.board.extract_masks();

        if self.pattern.iter().any(|&p| x_bits & p == p) {
            return Some(GameStatus::Win(Who::Computer));
        }

        if self.pattern.iter().any(|&p| o_bits & p == p) {
            return Some(GameStatus::Win(Who::Player));
        }

        let cells = (self.board.size as usize) * (self.board.size as usize);
        if (x_bits | o_bits).count_ones() as usize == cells {
            return Some(GameStatus::Draw);
        }

        None
    }

    fn minimax(&mut self, player: Who, mut alpha: i8, mut beta: i8) -> i8 {
        if let Some(&v) = self.memo.get(&self.board.bits) {
            return v;
        }

        if let Some(state) = self.status() {
            let score = match state {
                GameStatus::Win(Who::Computer) => 10,
                GameStatus::Win(Who::Player) => -10,
                GameStatus::Draw => 0,
            };
            self.memo.insert(self.board.bits, score);
            return score;
        }

        let mut best = match player {
            Who::Computer => i8::MIN,
            Who::Player => i8::MAX,
        };

        let mut mask = self.board.empty_mask();

        while mask != 0 {
            let idx = mask.trailing_zeros() as usize;
            mask &= mask - 1;

            let old = self.board.make_move(idx, player);
            let score = self.minimax(player.other(), alpha, beta);
            self.board.unmake_move(idx, old);

            match player {
                Who::Computer => {
                    best = best.max(score);
                    alpha = alpha.max(score);
                }
                Who::Player => {
                    best = best.min(score);
                    beta = beta.min(score);
                }
            }

            if beta <= alpha {
                break;
            }
        }

        self.memo.insert(self.board.bits, best);
        best
    }

    fn best_move(&mut self) -> Option<(usize, usize)> {
        let mut best_score = i8::MIN;
        let mut best_move = None;

        let size = self.board.size as usize;
        let mut mask = self.board.empty_mask();

        while mask != 0 {
            let idx = mask.trailing_zeros() as usize;
            mask &= mask - 1;

            let old = self.board.make_move(idx, Who::Computer);
            let score = self.minimax(Who::Player, i8::MIN, i8::MAX);
            self.board.unmake_move(idx, old);

            if score > best_score {
                best_score = score;

                let x = idx % size;
                let y = idx / size;

                best_move = Some((x, y));
            }
        }

        best_move
    }
}

struct Ai {
    // pattern: Vec<u64>,
}

impl Player for Ai {
    fn call(&self, board: &mut PlayingBoard) -> Result<(), Error> {
        let bitboard = BitBoard::from_playing_board(board);

        let mut tree = GameTree {
            board: bitboard,
            memo: HashMap::new(),
            pattern: Vec::new(),
        };

        tree.make_win_pattern(board.size);

        if let Some((x, y)) = tree.best_move() {
            board.turn(Who::Computer, x, y)?;
            Ok(())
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

        match self.board.check_win()? {
            Some(val) => self.ui.painter.draw_win(val),
            None => (),
        }

        Ok(())
    }
}

fn main() {
    let mut game = Game::new(4);
    match game.run() {
        Ok(()) => (),
        Err(err) => println!("Игра аварино завершена - {:?}", err),
    }
}
