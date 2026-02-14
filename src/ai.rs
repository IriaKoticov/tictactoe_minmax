impl Player for Ai {
    fn call(&self, board: &mut PlayingBoard) -> Result<(), Error> {
        let mut tree = TurnTree::new(board);

        let root = Node {
            board: board.clone(),
            player: Who::Computer,
            scope: 0,
            parent: 0,
            children: Vec::new(),
        };

        tree.tree.push(root);

        tree.minimax(0);

        let root = &tree.tree[0];

        let best_child = tree
            .tree
            .iter()
            .filter(|n| n.parent == 0)
            .max_by_key(|n| n.scope)
            .ok_or(Error::NoMove)?;

        let (x, y) = find_diff(&root.board, &best_child.board);

        board.turn(Who::Computer, x, y);

        Ok(())
    }


    struct TurnTree {
        tree: Vec<Node>,
    }

    fn generate_moves(board: &PlayingBoard) -> Vec<(usize, usize)> {
        let mut moves = Vec::new();
        for y in 0..board.size {
            for x in 0..board.size {
                if board.is_empty(x, y) {
                    moves.push((x, y));
                }
            }
        }
        moves
    }

    fn evaluate(board: &PlayingBoard) -> i8 {
        match board.check_win() {
            Some(GameStatus::Win(Who::Computer)) => 20,
            Some(GameStatus::Win(Who::Player)) => 0,
            Some(GameStatus::Draw) => 10,
            None => panic!("evaluate called on non-terminal node"),
        }
    }

    impl TurnTree {
        fn new(board: &PlayingBoard) -> Self {
            Self { tree: Vec::new() }
        }

        fn minimax(&mut self, node_index: usize) -> i8 {
            let player = self.tree[node_index].player;
            let board = self.tree[node_index].board.clone();

            if let Some(_) = board.check_win() {
                let score = evaluate(&board);
                self.tree[node_index].scope = score;
                return score;
            }

            let moves = generate_moves(&board);

            let mut best_score = match player {
                Who::Computer => i8::MIN, // MAX
                Who::Player => i8::MAX,   // MIN
            };

            for (x, y) in moves {
                let mut new_board = board.clone();
                new_board.turn(player.clone(), x, y);

                let child = Node {
                    board: new_board,
                    player: match player {
                        Who::Computer => Who::Player,
                        Who::Player => Who::Computer,
                    },
                    scope: 0,
                    parent: node_index,
                    children: Vec::new(),
                };

                let child_index = self.tree.len();
                self.tree.push(child);

                let child_score = self.minimax(child_index);

                match player {
                    Who::Computer => {
                        best_score = best_score.max(child_score);
                    }
                    Who::Player => {
                        best_score = best_score.min(child_score);
                    }
                }
            }

            self.tree[node_index].scope = best_score;
            best_score
        }
    }

    struct Ai {}

    fn find_diff(old: &PlayingBoard, new: &PlayingBoard) -> (usize, usize) {
        for y in 0..old.size {
            for x in 0..old.size {
                if old.board[y][x] != new.board[y][x] {
                    return (x, y);
                }
            }
        }
        panic!("No difference found");
    }

    struct Node {
        board: PlayingBoard,
        player: Who,
        scope: i8, //0-min, 10 - draw, 20 - max
        parent: usize,
        children: Vec<Node>,
    }
