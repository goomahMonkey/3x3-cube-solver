pub mod cube {
    use crate::cube::moves::{Direction, Face, Move};
    use std::{array::from_fn, fmt};

    #[derive(Debug)]
    pub struct CubeError;

    #[derive(Debug, Clone, PartialEq)]
    pub struct Cube {
        corners: [pieces::Corner; 8],
        co: [pieces::CO; 8],
        edges: [pieces::Edge; 12],
        eo: [pieces::EO; 12],
    }

    impl Cube {
        pub fn turn(&mut self, mv: Move) {
            turn_corner_permutation(&mut self.corners, mv);
            turn_co(&mut self.co, mv);
            turn_edge_permutation(&mut self.edges, mv);
            turn_eo(&mut self.eo, mv);
        }

        pub fn random() -> Self {
            use pieces::{CO, Corner, EO, Edge};
            use rand::{random_range, rng, seq::SliceRandom};

            let mut rng = rng();
            let mut corners = [
                Corner::URF,
                Corner::ULF,
                Corner::ULB,
                Corner::URB,
                Corner::DRF,
                Corner::DLF,
                Corner::DLB,
                Corner::DRB,
            ];
            let mut edges = [
                Edge::UR,
                Edge::UF,
                Edge::UL,
                Edge::UB,
                Edge::DR,
                Edge::DF,
                Edge::DL,
                Edge::DB,
                Edge::RF,
                Edge::LF,
                Edge::LB,
                Edge::RB,
            ];
            corners.shuffle(&mut rng);
            edges.shuffle(&mut rng);
            if input::permutation_parity(&corners) != input::permutation_parity(&edges) {
                edges.swap(0, 1);
            }
            let mut co = from_fn(|_| match random_range(0..3) {
                0 => CO::O,
                1 => CO::Plus,
                2 => CO::Minus,
                _ => unreachable!("Random integer from 0..3 is not 0, 1, or 2"),
            });
            let corner_twist_sum: u8 = co.iter().map(|co| *co as u8).sum();
            if !corner_twist_sum.is_multiple_of(3) {
                co[7] = CO::from((3 - (corner_twist_sum % 3) + co[7] as u8) % 3)
            }
            let mut eo = from_fn(|_| match random_range(0..2) {
                0 => EO::Good,
                1 => EO::Bad,
                _ => unreachable!("Random integer from 0..2 is not 0 or 1"),
            });
            let bad_edge_sum: u8 = eo.iter().map(|eo| *eo as u8).sum();
            if !bad_edge_sum.is_multiple_of(2) {
                eo[11] = EO::from((eo[11] as u8 + 1) % 2);
            }
            Self {
                corners,
                co,
                edges,
                eo,
            }
        }
    }

    impl fmt::Display for Cube {
        fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            use crate::cube::pieces::{Corner, Edge};

            let format_color = |color| {
                format!(
                    "\x1b[{}m█▋\x1b[0m",
                    match color {
                        "w" => "97",
                        "o" => "38;5;208",
                        "g" => "92",
                        "r" => "91",
                        "b" => "94",
                        "y" => "93",
                        _ => "0",
                    }
                )
            };
            let corner_facelets: [[String; 3]; 8] = from_fn(|corner_index| {
                let mut corners = match self.corners[corner_index] {
                    Corner::URF => ["w", "r", "g"],
                    Corner::ULF => ["w", "g", "o"],
                    Corner::ULB => ["w", "o", "b"],
                    Corner::URB => ["w", "b", "r"],
                    Corner::DRF => ["y", "g", "r"],
                    Corner::DLF => ["y", "o", "g"],
                    Corner::DLB => ["y", "b", "o"],
                    Corner::DRB => ["y", "r", "b"],
                };
                corners.rotate_right(self.co[corner_index] as usize);
                corners.map(format_color)
            });
            let edge_facelets: [[String; 2]; 12] = from_fn(|edge_index| {
                let mut edges = match self.edges[edge_index] {
                    Edge::UR => ["w", "r"],
                    Edge::UF => ["w", "g"],
                    Edge::UL => ["w", "o"],
                    Edge::UB => ["w", "b"],
                    Edge::DR => ["y", "r"],
                    Edge::DF => ["y", "g"],
                    Edge::DL => ["y", "o"],
                    Edge::DB => ["y", "b"],
                    Edge::RF => ["g", "r"],
                    Edge::LF => ["g", "o"],
                    Edge::LB => ["b", "o"],
                    Edge::RB => ["b", "r"],
                };
                edges.rotate_right(self.eo[edge_index] as usize);
                edges.map(format_color)
            });
            let mut facelets: input::Facelets = from_fn(|_| String::new());
            fill_facelets(&mut facelets, &input::CORNER_INDICES, &corner_facelets);
            fill_facelets(&mut facelets, &input::EDGE_INDICES, &edge_facelets);

            fn fill_facelets<const N: usize, const M: usize>(
                facelets: &mut input::Facelets,
                piece_indices: &[[usize; M]; N],
                piece_facelets: &[[String; M]; N],
            ) {
                for (piece_index, indices) in piece_indices.iter().enumerate() {
                    for (index_index, index) in indices.iter().enumerate() {
                        facelets[*index] = piece_facelets[piece_index][index_index].clone()
                    }
                }
            }
            for (facelet_index, color) in ["w", "o", "g", "r", "b", "y"].iter().enumerate() {
                facelets[[4, 22, 25, 28, 31, 49][facelet_index]] = format_color(*color);
            }
            for (index, facelet) in facelets.iter().enumerate() {
                if [0, 3, 6, 45, 48, 51].contains(&index) {
                    write!(f, "      ")?;
                }
                write!(f, "{}", facelet)?;
                if [2, 5, 8, 20, 32, 44, 47, 50, 53].contains(&index) {
                    writeln!(f)?;
                }
            }
            write!(f, "")
        }
    }

    fn turn_corner_permutation(corner_permutation: &mut [pieces::Corner; 8], mv: Move) {
        turn_pieces(
            corner_permutation,
            corner_indices(mv.face()),
            mv.direction(),
        );
    }

    fn turn_co(co: &mut [pieces::CO; 8], mv: Move) {
        let corner_indices = corner_indices(mv.face());
        turn_pieces(co, corner_indices, mv.direction());
        if matches!(mv.face(), Face::R | Face::L | Face::F | Face::B)
            && mv.direction() != Direction::Double
        {
            co[corner_indices[0]] = co[corner_indices[0]].twist_clockwise();
            co[corner_indices[1]] = co[corner_indices[1]].twist_counterclockwise();
            co[corner_indices[2]] = co[corner_indices[2]].twist_clockwise();
            co[corner_indices[3]] = co[corner_indices[3]].twist_counterclockwise();
        }
    }

    fn turn_edge_permutation(edge_permutation: &mut [pieces::Edge; 12], mv: Move) {
        turn_pieces(edge_permutation, edge_indices(mv.face()), mv.direction());
    }

    fn turn_eo(eo: &mut [pieces::EO; 12], mv: Move) {
        let edge_indices = edge_indices(mv.face());
        turn_pieces(eo, edge_indices, mv.direction());
        if matches!(mv.face(), Face::F | Face::B) && mv.direction() != Direction::Double {
            for index in edge_indices {
                eo[index] = eo[index].flip();
            }
        }
    }

    fn corner_indices(face: Face) -> [usize; 4] {
        match face {
            Face::U => [0, 1, 2, 3],
            Face::D => [4, 7, 6, 5],
            Face::R => [3, 7, 4, 0],
            Face::L => [1, 5, 6, 2],
            Face::F => [0, 4, 5, 1],
            Face::B => [2, 6, 7, 3],
        }
    }

    fn edge_indices(face: Face) -> [usize; 4] {
        match face {
            Face::U => [0, 1, 2, 3],
            Face::D => [4, 7, 6, 5],
            Face::R => [0, 11, 4, 8],
            Face::L => [2, 9, 6, 10],
            Face::F => [1, 8, 5, 9],
            Face::B => [3, 10, 7, 11],
        }
    }

    fn turn_pieces<T: Copy, const N: usize>(
        pieces: &mut [T; N],
        indices: [usize; 4],
        direction: Direction,
    ) {
        let mut new_pieces: [T; 4] = from_fn(|i| pieces[indices[i]]);
        match direction {
            Direction::Clockwise => new_pieces.rotate_right(1),
            Direction::Counterclockwise => new_pieces.rotate_left(1),
            Direction::Double => new_pieces.rotate_right(2),
        }
        for i in 0..4 {
            pieces[indices[i]] = new_pieces[i];
        }
    }

    pub(crate) mod conversions {
        use crate::cube::{
            FACTORIAL,
            pieces::{CO, Corner, EO, Edge},
        };
        use std::array::from_fn;

        pub(crate) fn encode_co(co: &[CO; 8]) -> u16 {
            let mut code = 0;
            for (index, orientation) in co.iter().take(7).enumerate() {
                code += (*orientation as u16) * 3u16.pow(index as u32);
            }
            code
        }

        pub(crate) fn decode_co(code: u16) -> [CO; 8] {
            let mut code = code;
            let mut corner_twist_sum = 0;
            from_fn(|trit| {
                if trit == 7 {
                    return CO::from((3 - (corner_twist_sum % 3)) % 3);
                }
                let co = CO::from((code % 3) as u8);
                corner_twist_sum += (code % 3) as u8;
                code /= 3;
                co
            })
        }

        pub(crate) fn encode_eo(eo: &[EO; 12]) -> u16 {
            let mut code = 0;
            for (index, orientation) in eo.iter().take(11).enumerate() {
                code |= (*orientation as u16) << index;
            }
            code
        }

        pub(crate) fn decode_eo(code: u16) -> [EO; 12] {
            from_fn(|bit| {
                if bit == 11 {
                    return EO::from(code.count_ones() as u8 & 1);
                }
                EO::from((code >> bit) as u8 & 1)
            })
        }

        pub(crate) fn encode_equator_combination(edge_permutation: &[Edge; 12]) -> u16 {
            let mut equator_indices = [0usize; 4];
            let mut equator_index_index = 0;
            for (index, edge) in edge_permutation.iter().enumerate() {
                if matches!(edge, Edge::RF | Edge::LF | Edge::LB | Edge::RB) {
                    equator_indices[equator_index_index] = index;
                    equator_index_index += 1;
                }
            }
            let mut code = 0u16;
            for (i, equator_edge) in equator_indices.iter().enumerate() {
                code += ncr(*equator_edge as u32, (i + 1) as u32) as u16;
            }
            code
        }

        pub(crate) fn encode_equator_position(equator_edge_locations: &[bool; 12]) -> u16 {
            let mut equator_indices = [0usize; 4];
            let mut equator_index_index = 0;
            for (index, edge) in equator_edge_locations.iter().enumerate() {
                if *edge {
                    equator_indices[equator_index_index] = index;
                    equator_index_index += 1;
                }
            }
            let mut code = 0u16;
            for (i, equator_edge) in equator_indices.iter().enumerate() {
                code += ncr(*equator_edge as u32, (i + 1) as u32) as u16;
            }
            code
        }

        pub(crate) fn decode_equator_combination(code: u16) -> [bool; 12] {
            let mut code = code;
            let mut positions = [0; 4];
            for i in (1..=4).rev() {
                let mut position = 12 - (5 - i);
                while ncr(position, i) > code as u32 {
                    position -= 1;
                }
                positions[i as usize - 1] = position;
                code -= ncr(position, i) as u16;
            }
            from_fn(|i| positions.contains(&(i as u32)))
        }

        pub(crate) fn encode_corner_permutation(corner_permutation: &[Corner; 8]) -> u16 {
            encode_lehmer(corner_permutation)
        }

        pub(crate) fn decode_corner_permutation(code: u16) -> [Corner; 8] {
            decode_lehmer(code, 0)
        }

        pub(crate) fn encode_domino_edge_permutation(edge_permutation: &[Edge; 12]) -> u16 {
            encode_lehmer::<Edge, 8>(&edge_permutation[..8].try_into().unwrap())
        }

        pub(crate) fn decode_domino_edge_permutation(code: u16) -> [Edge; 8] {
            decode_lehmer::<Edge, 8>(code, 0)
        }

        pub(crate) fn encode_equator_permutation(edge_permutation: &[Edge; 12]) -> u8 {
            encode_lehmer::<Edge, 4>(&edge_permutation[8..12].try_into().unwrap()) as u8
        }

        pub(crate) fn decode_equator_permutation(code: u8) -> [Edge; 4] {
            decode_lehmer::<Edge, 4>(code as u16, 8)
        }

        fn ncr(n: u32, r: u32) -> u32 {
            if r > n {
                return 0;
            }
            FACTORIAL[n as usize] / (FACTORIAL[r as usize] * FACTORIAL[(n - r) as usize])
        }

        fn encode_lehmer<T: super::pieces::Piece + Clone, const N: usize>(
            permutation: &[T; N],
        ) -> u16 {
            let mut code = 0;
            for i in 0..N {
                let before = permutation[i + 1..]
                    .iter()
                    .filter(|&piece| piece.clone().into() < permutation[i].clone().into())
                    .count();
                code += before as u32 * FACTORIAL[N - i - 1];
            }
            code as u16
        }

        fn decode_lehmer<T: super::pieces::Piece, const N: usize>(code: u16, offset: u8) -> [T; N] {
            let mut code = code as u32;
            let mut available_pieces: Vec<u8> = (offset..offset + N as u8).collect();
            from_fn(|index| {
                let factorial = FACTORIAL[N - index - 1];
                let index = code as usize / factorial as usize;
                code %= factorial;
                T::from(available_pieces.remove(index))
            })
        }
    }

    pub mod phases {
        use std::array::from_fn;

        pub mod search {
            use crate::cube::{
                Cube,
                moves::{Face, Move},
                phases::{phase_1::Phase1, phase_2::Phase2},
            };
            use std::collections::HashSet;

            pub fn find_solution(
                cube: Cube,
                max_moves: u8,
            ) -> Result<Vec<Move>, crate::cube::CubeError> {
                if max_moves < 20 {
                    println!("A cube might not be solvable in less than 20 moves");
                    return Err(crate::cube::CubeError);
                }
                let mut phase_1_cube = Phase1::from(&cube);
                let mut search = Phase1Search {
                    max_depth: max_moves,
                    threshold: phase_1_cube.heuristic(),
                    min_exceeded: u8::MAX,
                    path: &mut Vec::with_capacity(max_moves as usize),
                    original_cube: &cube,
                    max_moves,
                    banned: &mut HashSet::new(),
                };
                loop {
                    search.min_exceeded = u8::MAX;
                    if search_phase_1(&mut phase_1_cube, 0, None, None, &mut search) {
                        return Ok(search.path.clone());
                    } else if search.min_exceeded == u8::MAX {
                        return Err(crate::cube::CubeError);
                    } else {
                        search.threshold = search.min_exceeded;
                        search.path.clear();
                        phase_1_cube = Phase1::from(&cube);
                    }
                }
            }

            fn search_phase_1(
                state: &mut Phase1,
                depth: u8,
                previous_face: Option<Face>,
                previous_previous_face: Option<Face>,
                search: &mut Phase1Search,
            ) -> bool {
                if depth == search.max_depth && !state.is_goal() {
                    return false;
                }
                let f = depth + state.heuristic();
                if f > search.threshold {
                    search.min_exceeded = search.min_exceeded.min(f);
                    return false;
                }
                if state.is_goal() {
                    let mut candidate = search.original_cube.clone();
                    for mv in search.path.iter() {
                        candidate.turn(*mv)
                    }
                    let mut phase_2_cube = Phase2::from(&candidate);
                    let remaining_moves = search.max_moves - depth;
                    if phase_2_cube.heuristic() <= remaining_moves
                        && !search.banned.contains(&phase_2_cube)
                        && let Some(mut solution) = ida_star_phase_2(
                            &mut phase_2_cube,
                            remaining_moves,
                            if let Some(mv) = search.path.last() {
                                Some(mv.face())
                            } else {
                                None
                            },
                        )
                    {
                        if let Some(phase_1_last_move) = search.path.last() {
                            if let Some(phase_2_first_move) = solution.first() {
                                if phase_1_last_move.face() == phase_2_first_move.face() {
                                    solution[0] = Move::new(
                                        solution[0].face(),
                                        phase_1_last_move.direction().inverse(),
                                    );
                                    search.path.pop();
                                }
                            }
                        }
                        search.path.extend(solution);
                        return true;
                    }
                    search.banned.insert(Phase2::from(&candidate));
                }
                for current_move in Phase1::MOVES.iter() {
                    if previous_face == Some(current_move.face())
                        || previous_face == Some(current_move.face().inverse())
                            && previous_previous_face == Some(current_move.face())
                    {
                        continue;
                    }
                    state.turn(*current_move);
                    search.path.push(*current_move);
                    if search_phase_1(
                        state,
                        depth + 1,
                        Some(current_move.face()),
                        previous_face,
                        search,
                    ) {
                        return true;
                    } else {
                        search.path.pop();
                        state.turn(current_move.inverse())
                    }
                }
                false
            }

            fn ida_star_phase_2(
                state: &mut Phase2,
                max_depth: u8,
                phase_1_ending_face: Option<Face>,
            ) -> Option<Vec<Move>> {
                let mut search = Phase2Search {
                    max_depth,
                    threshold: state.heuristic(),
                    min_exceeded: u8::MAX,
                    path: &mut Vec::with_capacity(max_depth as usize),
                };
                loop {
                    search.min_exceeded = u8::MAX;
                    if search_phase_2(state, 0, None, None, &mut search, phase_1_ending_face) {
                        return Some(search.path.clone());
                    } else if search.min_exceeded == u8::MAX || search.min_exceeded > max_depth {
                        return None;
                    } else {
                        search.threshold = search.min_exceeded;
                        search.path.clear();
                    }
                }
            }

            fn search_phase_2(
                state: &mut Phase2,
                depth: u8,
                previous_face: Option<Face>,
                previous_previous_face: Option<Face>,
                search: &mut Phase2Search,
                phase_1_ending_face: Option<Face>,
            ) -> bool {
                if (depth
                    - if let Some(first_move) = search.path.first() {
                        (if let Some(face) = phase_1_ending_face {
                            face == first_move.face()
                        } else {
                            false
                        }) as u8
                    } else {
                        0
                    })
                    == search.max_depth
                    && !state.is_goal()
                {
                    return false;
                }
                let f = depth + state.heuristic();
                if f > search.threshold {
                    search.min_exceeded = search.min_exceeded.min(f);
                    return false;
                }
                if state.is_goal() {
                    return true;
                }
                for current_move in Phase2::MOVES.iter() {
                    if previous_face == Some(current_move.face())
                        || previous_face == Some(current_move.face().inverse())
                            && previous_previous_face == Some(current_move.face())
                    {
                        continue;
                    }
                    state.turn(*current_move);
                    search.path.push(*current_move);
                    if search_phase_2(
                        state,
                        depth + 1,
                        Some(current_move.face()),
                        previous_face,
                        search,
                        phase_1_ending_face,
                    ) {
                        return true;
                    } else {
                        search.path.pop();
                        state.turn(current_move.inverse())
                    }
                }
                false
            }

            struct Phase1Search<'a> {
                max_depth: u8,
                threshold: u8,
                min_exceeded: u8,
                path: &'a mut Vec<Move>,
                original_cube: &'a Cube,
                max_moves: u8,
                banned: &'a mut HashSet<Phase2>,
            }

            struct Phase2Search<'a> {
                max_depth: u8,
                threshold: u8,
                min_exceeded: u8,
                path: &'a mut Vec<Move>,
            }

            pub(crate) trait SearchState {
                const MOVES: &'static [Move];

                fn heuristic(&self) -> u8;
                fn is_goal(&self) -> bool;
                fn turn(&mut self, mv: Move);
            }
        }

        pub fn load_tables() {
            use std::sync::LazyLock;

            LazyLock::force(&phase_1::CO_MOVES);
            LazyLock::force(&phase_1::EO_MOVES);
            LazyLock::force(&phase_1::EQUATOR_MOVES);
            LazyLock::force(&phase_1::CO_EQUATOR_DISTANCE_TABLE);
            LazyLock::force(&phase_1::EO_EQUATOR_DISTANCE_TABLE);
            LazyLock::force(&phase_2::CP_MOVES);
            LazyLock::force(&phase_2::DOMINO_EP_MOVES);
            LazyLock::force(&phase_2::EQUATOR_PERMUTATION_MOVES);
            LazyLock::force(&phase_2::CP_EQUATOR_DISTANCE_TABLE);
            LazyLock::force(&phase_2::DOMINO_EP_EQUATOR_DISTANCE_TABLE);
        }

        mod phase_1 {
            use super::{load_distance_tables, load_moves, search::SearchState};
            use crate::cube::{conversions, moves::Move};
            use std::{array::from_fn, sync::LazyLock};

            #[derive(Debug, PartialEq)]
            pub(crate) struct Phase1 {
                co: u16,
                eo: u16,
                equator: u16,
            }

            impl SearchState for Phase1 {
                const MOVES: &'static [Move] = &ALL_MOVES;

                fn heuristic(&self) -> u8 {
                    CO_EQUATOR_DISTANCE_TABLE[self.co as usize * 495 + self.equator as usize].max(
                        EO_EQUATOR_DISTANCE_TABLE[self.eo as usize * 495 + self.equator as usize],
                    )
                }

                fn is_goal(&self) -> bool {
                    *self == DOMINO_CUBE
                }

                fn turn(&mut self, mv: Move) {
                    self.co = CO_MOVES[self.co as usize][mv as usize];
                    self.eo = EO_MOVES[self.eo as usize][mv as usize];
                    self.equator = EQUATOR_MOVES[self.equator as usize][mv as usize];
                }
            }

            impl From<&crate::cube::Cube> for Phase1 {
                fn from(cube: &crate::cube::Cube) -> Self {
                    Self {
                        co: conversions::encode_co(&cube.co),
                        eo: conversions::encode_eo(&cube.eo),
                        equator: conversions::encode_equator_combination(&cube.edges),
                    }
                }
            }

            pub(crate) static CO_MOVES: LazyLock<Box<[[u16; 18]; 2187]>> =
                LazyLock::new(|| load_moves(generate_co_moves, "co_moves.bin"));
            pub(crate) static EO_MOVES: LazyLock<Box<[[u16; 18]; 2048]>> =
                LazyLock::new(|| load_moves(generate_eo_moves, "eo_moves.bin"));
            pub(crate) static EQUATOR_MOVES: LazyLock<Box<[[u16; 18]; 495]>> =
                LazyLock::new(|| {
                    load_moves(
                        generate_equator_combination_moves,
                        "equator_combination_moves.bin",
                    )
                });
            pub(crate) static CO_EQUATOR_DISTANCE_TABLE: LazyLock<Box<[u8; 2187 * 495]>> =
                LazyLock::new(|| {
                    load_distance_tables(
                        generate_co_equator_distance_table,
                        "co_equator_distance_table.bin",
                    )
                });
            pub(crate) static EO_EQUATOR_DISTANCE_TABLE: LazyLock<Box<[u8; 2048 * 495]>> =
                LazyLock::new(|| {
                    load_distance_tables(
                        generate_eo_equator_distance_table,
                        "eo_equator_distance_table.bin",
                    )
                });

            fn generate_co_moves() -> Box<[[u16; 18]; 2187]> {
                Box::new(from_fn(|code| {
                    from_fn(|mv| {
                        let mut co = conversions::decode_co(code as u16);
                        crate::cube::turn_co(&mut co, ALL_MOVES[mv]);
                        conversions::encode_co(&co)
                    })
                }))
            }

            fn generate_eo_moves() -> Box<[[u16; 18]; 2048]> {
                Box::new(from_fn(|code| {
                    from_fn(|mv| {
                        let mut eo = conversions::decode_eo(code as u16);
                        crate::cube::turn_eo(&mut eo, ALL_MOVES[mv]);
                        conversions::encode_eo(&eo)
                    })
                }))
            }

            fn generate_equator_combination_moves() -> Box<[[u16; 18]; 495]> {
                Box::new(from_fn(|code| {
                    from_fn(|mv| {
                        let mut equator_locations =
                            conversions::decode_equator_combination(code as u16);
                        crate::cube::turn_pieces(
                            &mut equator_locations,
                            crate::cube::edge_indices(ALL_MOVES[mv].face()),
                            ALL_MOVES[mv].direction(),
                        );
                        conversions::encode_equator_position(&equator_locations)
                    })
                }))
            }

            fn generate_co_equator_distance_table() -> Box<[u8; 2187 * 495]> {
                let mut table = Box::from([u8::MAX; 2187 * 495]);
                super::reverse_bfs(&mut table, &CO_MOVES, &EQUATOR_MOVES, 0, 494);
                table
            }

            fn generate_eo_equator_distance_table() -> Box<[u8; 2048 * 495]> {
                let mut table = Box::from([u8::MAX; 2048 * 495]);
                super::reverse_bfs(&mut table, &EO_MOVES, &EQUATOR_MOVES, 0, 494);
                table
            }

            const DOMINO_CUBE: Phase1 = Phase1 {
                co: 0,
                eo: 0,
                equator: 494,
            };

            const ALL_MOVES: [Move; 18] = [
                Move::U,
                Move::Up,
                Move::U2,
                Move::D,
                Move::Dp,
                Move::D2,
                Move::R,
                Move::Rp,
                Move::R2,
                Move::L,
                Move::Lp,
                Move::L2,
                Move::F,
                Move::Fp,
                Move::F2,
                Move::B,
                Move::Bp,
                Move::B2,
            ];
        }

        mod phase_2 {
            use super::{load_distance_tables, load_moves, search::SearchState};
            use crate::cube::{conversions, moves::Move, pieces::Edge};
            use std::{array::from_fn, sync::LazyLock};

            #[derive(PartialEq, Eq, Hash)]
            pub(crate) struct Phase2 {
                corners: u16,
                domino_edges: u16,
                equator_edges: u8,
            }

            impl SearchState for Phase2 {
                const MOVES: &'static [Move] = &ALL_DOMINO_MOVES;

                fn heuristic(&self) -> u8 {
                    CP_EQUATOR_DISTANCE_TABLE
                        [self.corners as usize * 24 + self.equator_edges as usize]
                        .max(
                            DOMINO_EP_EQUATOR_DISTANCE_TABLE
                                [self.domino_edges as usize * 24 + self.equator_edges as usize],
                        )
                }

                fn is_goal(&self) -> bool {
                    *self == SOLVED_CUBE
                }

                fn turn(&mut self, mv: Move) {
                    let index = match mv {
                        Move::U => 0,
                        Move::Up => 1,
                        Move::U2 => 2,
                        Move::D => 3,
                        Move::Dp => 4,
                        Move::D2 => 5,
                        Move::R2 => 6,
                        Move::L2 => 7,
                        Move::F2 => 8,
                        Move::B2 => 9,
                        _ => {
                            panic!("Phase 2 must only use domino moves ({{U, D, R2, L2, F2, B2}})")
                        }
                    };
                    self.corners = CP_MOVES[self.corners as usize][index];
                    self.domino_edges = DOMINO_EP_MOVES[self.domino_edges as usize][index];
                    self.equator_edges =
                        EQUATOR_PERMUTATION_MOVES[self.equator_edges as usize][index];
                }
            }

            impl From<&crate::cube::Cube> for Phase2 {
                fn from(cube: &crate::cube::Cube) -> Self {
                    Self {
                        corners: conversions::encode_corner_permutation(&cube.corners),
                        domino_edges: conversions::encode_domino_edge_permutation(&cube.edges),
                        equator_edges: conversions::encode_equator_permutation(&cube.edges),
                    }
                }
            }

            pub(crate) static CP_MOVES: LazyLock<Box<[[u16; 10]; 40320]>> =
                LazyLock::new(|| load_moves(generate_cp_moves, "cp_moves.bin"));
            pub(crate) static DOMINO_EP_MOVES: LazyLock<Box<[[u16; 10]; 40320]>> =
                LazyLock::new(|| load_moves(generate_domino_ep_moves, "domino_ep_moves.bin"));
            pub(crate) static EQUATOR_PERMUTATION_MOVES: LazyLock<Box<[[u8; 10]; 24]>> =
                LazyLock::new(|| {
                    load_moves(
                        generate_equator_permutation_moves,
                        "equator_permutation_moves.bin",
                    )
                });
            pub(crate) static CP_EQUATOR_DISTANCE_TABLE: LazyLock<Box<[u8; 40320 * 24]>> =
                LazyLock::new(|| {
                    load_distance_tables(
                        generate_cp_equator_distance_table,
                        "cp_equator_distance_table.bin",
                    )
                });
            pub(crate) static DOMINO_EP_EQUATOR_DISTANCE_TABLE: LazyLock<Box<[u8; 40320 * 24]>> =
                LazyLock::new(|| {
                    load_distance_tables(
                        generate_domino_ep_equator_distance_table,
                        "ep_equator_distance_table.bin",
                    )
                });

            fn generate_cp_moves() -> Box<[[u16; 10]; 40320]> {
                Box::new(from_fn(|code| {
                    from_fn(|mv| {
                        let mut cp = conversions::decode_corner_permutation(code as u16);
                        crate::cube::turn_corner_permutation(&mut cp, ALL_DOMINO_MOVES[mv]);
                        conversions::encode_corner_permutation(&cp)
                    })
                }))
            }

            fn generate_domino_ep_moves() -> Box<[[u16; 10]; 40320]> {
                Box::new(from_fn(|code| {
                    from_fn(|mv| {
                        let domino_ep = conversions::decode_domino_edge_permutation(code as u16);
                        let mut edges = [Edge::UR; 12];
                        edges[..8].copy_from_slice(&domino_ep);
                        crate::cube::turn_edge_permutation(&mut edges, ALL_DOMINO_MOVES[mv]);
                        conversions::encode_domino_edge_permutation(&edges)
                    })
                }))
            }

            fn generate_equator_permutation_moves() -> Box<[[u8; 10]; 24]> {
                Box::new(from_fn(|code| {
                    from_fn(|mv| {
                        let equator = conversions::decode_equator_permutation(code as u8);
                        let mut edges = [Edge::UR; 12];
                        edges[8..].copy_from_slice(&equator);
                        crate::cube::turn_edge_permutation(&mut edges, ALL_DOMINO_MOVES[mv]);
                        conversions::encode_equator_permutation(&edges)
                    })
                }))
            }

            fn generate_cp_equator_distance_table() -> Box<[u8; 40320 * 24]> {
                let mut table = Box::from([u8::MAX; 40320 * 24]);
                super::reverse_bfs(&mut table, &CP_MOVES, &EQUATOR_PERMUTATION_MOVES, 0, 0);
                table
            }

            fn generate_domino_ep_equator_distance_table() -> Box<[u8; 40320 * 24]> {
                let mut table = Box::from([u8::MAX; 40320 * 24]);
                super::reverse_bfs(
                    &mut table,
                    &DOMINO_EP_MOVES,
                    &EQUATOR_PERMUTATION_MOVES,
                    0,
                    0,
                );
                table
            }

            const SOLVED_CUBE: Phase2 = Phase2 {
                corners: 0,
                domino_edges: 0,
                equator_edges: 0,
            };

            const ALL_DOMINO_MOVES: [Move; 10] = [
                Move::U,
                Move::Up,
                Move::U2,
                Move::D,
                Move::Dp,
                Move::D2,
                Move::R2,
                Move::L2,
                Move::F2,
                Move::B2,
            ];
        }

        fn load_moves<T: Copy + ToLeBytes, const N: usize, const M: usize>(
            table_generation_function: fn() -> Box<[[T; M]; N]>,
            table_name: &str,
        ) -> Box<[[T; M]; N]> {
            use std::{fs, path::PathBuf};

            let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
                .join("tables")
                .join(table_name);
            if path.exists() {
                let bytes = fs::read(&path).unwrap();

                Box::new(from_fn(|i| {
                    from_fn(|j| {
                        let index = (i * M + j) * T::SIZE;
                        T::from_le_bytes(&bytes[index..index + T::SIZE])
                    })
                }))
            } else {
                fs::create_dir_all(path.parent().unwrap()).unwrap();
                let table = table_generation_function();
                let mut bytes = Vec::with_capacity(N * M * T::SIZE);
                for value in table.iter().flatten() {
                    bytes.extend_from_slice(value.to_le_bytes().as_ref());
                }
                fs::write(path, bytes).unwrap();
                table
            }
        }

        fn load_distance_tables<const N: usize>(
            table_generation_function: fn() -> Box<[u8; N]>,
            table_name: &str,
        ) -> Box<[u8; N]> {
            use std::{fs, path::PathBuf};

            let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
                .join("tables")
                .join(table_name);
            if path.exists() {
                let bytes = fs::read(&path).unwrap();

                Box::new(from_fn(|i| bytes[i]))
            } else {
                fs::create_dir_all(path.parent().unwrap()).unwrap();
                let table = table_generation_function();
                let mut bytes = Vec::with_capacity(N);
                for value in table.iter() {
                    bytes.push(*value)
                }
                fs::write(path, bytes).unwrap();
                table
            }
        }

        trait ToLeBytes {
            type Bytes: AsRef<[u8]>;
            const SIZE: usize;

            fn to_le_bytes(self) -> Self::Bytes;
            fn from_le_bytes(bytes: &[u8]) -> Self;
        }

        impl ToLeBytes for u8 {
            type Bytes = [u8; 1];
            const SIZE: usize = 1;

            fn to_le_bytes(self) -> Self::Bytes {
                [self]
            }

            fn from_le_bytes(bytes: &[u8]) -> Self {
                bytes[0]
            }
        }

        impl ToLeBytes for u16 {
            type Bytes = [u8; 2];
            const SIZE: usize = 2;

            fn to_le_bytes(self) -> Self::Bytes {
                self.to_le_bytes()
            }

            fn from_le_bytes(bytes: &[u8]) -> Self {
                u16::from_le_bytes([bytes[0], bytes[1]])
            }
        }

        fn reverse_bfs<T, U, const N: usize, const M: usize, const P: usize, const Q: usize>(
            table: &mut Box<[u8; N]>,
            move_table_1: &[[T; Q]; M],
            move_table_2: &[[U; Q]; P],
            goal_state_1: T,
            goal_state_2: U,
        ) where
            T: Into<usize> + Copy,
            U: Into<usize> + Copy,
        {
            use std::collections::VecDeque;

            assert_eq!(N, M * P);
            assert!(goal_state_1.into() < M);
            assert!(goal_state_2.into() < P);
            let encode =
                |coordinate_1: T, coordinate_2: U| coordinate_1.into() * P + coordinate_2.into();
            let decode = |code: usize| (code / P, code % P);
            let mut queue = VecDeque::new();
            let goal_state = encode(goal_state_1, goal_state_2);
            table[goal_state] = 0;
            queue.push_back(goal_state);
            while let Some(state) = queue.pop_front() {
                let (state_1, state_2) = decode(state);
                for mv in 0..Q {
                    let next = encode(move_table_1[state_1][mv], move_table_2[state_2][mv]);
                    if table[next] != u8::MAX {
                        continue;
                    }
                    queue.push_back(next);
                    table[next] = table[state] + 1;
                }
            }
        }
    }

    const FACTORIAL: [u32; 13] = [
        1, 1, 2, 6, 24, 120, 720, 5040, 40320, 362880, 3628800, 39916800, 479001600,
    ];

    pub mod moves {
        use std::fmt;

        #[repr(u8)]
        #[derive(Clone, Copy, PartialEq)]
        pub(crate) enum Face {
            U,
            D,
            R,
            L,
            F,
            B,
        }

        impl Face {
            pub(crate) fn inverse(&self) -> Self {
                match self {
                    Self::U => Self::D,
                    Self::D => Self::U,
                    Self::R => Self::L,
                    Self::L => Self::R,
                    Self::F => Self::B,
                    Self::B => Self::F,
                }
            }
        }

        #[repr(u8)]
        #[derive(PartialEq)]
        pub(crate) enum Direction {
            Clockwise = 0,
            Counterclockwise = 1,
            Double = 2,
        }

        impl Direction {
            pub(crate) fn inverse(&self) -> Self {
                match self {
                    Self::Clockwise => Self::Counterclockwise,
                    Self::Counterclockwise => Self::Clockwise,
                    Self::Double => Self::Double,
                }
            }
        }

        #[repr(u8)]
        #[derive(Clone, Copy)]
        pub enum Move {
            U = 0,
            Up = 1,
            U2 = 2,
            D = 3,
            Dp = 4,
            D2 = 5,
            R = 6,
            Rp = 7,
            R2 = 8,
            L = 9,
            Lp = 10,
            L2 = 11,
            F = 12,
            Fp = 13,
            F2 = 14,
            B = 15,
            Bp = 16,
            B2 = 17,
        }

        impl Move {
            pub(crate) fn new(face: Face, direction: Direction) -> Self {
                match (face, direction) {
                    (Face::U, Direction::Clockwise) => Self::U,
                    (Face::U, Direction::Counterclockwise) => Self::Up,
                    (Face::U, Direction::Double) => Self::U2,
                    (Face::D, Direction::Clockwise) => Self::D,
                    (Face::D, Direction::Counterclockwise) => Self::Dp,
                    (Face::D, Direction::Double) => Self::D2,
                    (Face::R, Direction::Clockwise) => Self::R,
                    (Face::R, Direction::Counterclockwise) => Self::Rp,
                    (Face::R, Direction::Double) => Self::R2,
                    (Face::L, Direction::Clockwise) => Self::L,
                    (Face::L, Direction::Counterclockwise) => Self::Lp,
                    (Face::L, Direction::Double) => Self::L2,
                    (Face::F, Direction::Clockwise) => Self::F,
                    (Face::F, Direction::Counterclockwise) => Self::Fp,
                    (Face::F, Direction::Double) => Self::F2,
                    (Face::B, Direction::Clockwise) => Self::B,
                    (Face::B, Direction::Counterclockwise) => Self::Bp,
                    (Face::B, Direction::Double) => Self::B2,
                }
            }

            pub(crate) fn face(&self) -> Face {
                match self {
                    Self::U | Self::Up | Self::U2 => Face::U,
                    Self::D | Self::Dp | Self::D2 => Face::D,
                    Self::R | Self::Rp | Self::R2 => Face::R,
                    Self::L | Self::Lp | Self::L2 => Face::L,
                    Self::F | Self::Fp | Self::F2 => Face::F,
                    Self::B | Self::Bp | Self::B2 => Face::B,
                }
            }

            pub(crate) fn direction(&self) -> Direction {
                match self {
                    Self::U | Self::D | Self::R | Self::L | Self::F | Self::B => {
                        Direction::Clockwise
                    }
                    Self::Up | Self::Dp | Self::Rp | Self::Lp | Self::Fp | Self::Bp => {
                        Direction::Counterclockwise
                    }
                    Self::U2 | Self::D2 | Self::R2 | Self::L2 | Self::F2 | Self::B2 => {
                        Direction::Double
                    }
                }
            }

            pub fn inverse(&self) -> Self {
                Self::new(self.face(), self.direction().inverse())
            }
        }

        impl fmt::Display for Move {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                write!(
                    f,
                    "{}{}",
                    match self.face() {
                        Face::U => "U",
                        Face::D => "D",
                        Face::R => "R",
                        Face::L => "L",
                        Face::F => "F",
                        Face::B => "B",
                    },
                    match self.direction() {
                        Direction::Clockwise => "",
                        Direction::Counterclockwise => "'",
                        Direction::Double => "2",
                    }
                )
            }
        }
    }

    pub(crate) mod pieces {
        #[repr(u8)]
        #[allow(clippy::upper_case_acronyms)]
        #[derive(Debug, Clone, Copy, PartialEq)]
        pub(crate) enum Corner {
            URF = 0,
            ULF = 1,
            ULB = 2,
            URB = 3,
            DRF = 4,
            DLF = 5,
            DLB = 6,
            DRB = 7,
        }

        impl From<Corner> for u8 {
            fn from(corner: Corner) -> u8 {
                corner as u8
            }
        }

        impl From<u8> for Corner {
            fn from(value: u8) -> Self {
                match value {
                    0 => Self::URF,
                    1 => Self::ULF,
                    2 => Self::ULB,
                    3 => Self::URB,
                    4 => Self::DRF,
                    5 => Self::DLF,
                    6 => Self::DLB,
                    7 => Self::DRB,
                    _ => panic!("Value must be in 0..8"),
                }
            }
        }

        impl Piece for Corner {}

        #[repr(u8)]
        #[derive(Debug, Clone, Copy, PartialEq)]
        pub(crate) enum CO {
            O = 0,
            Plus = 1,
            Minus = 2,
        }

        impl CO {
            pub(crate) fn twist_clockwise(&self) -> Self {
                CO::from((*self as u8 + 1) % 3)
            }

            pub(crate) fn twist_counterclockwise(&self) -> Self {
                CO::from((*self as u8 + 2) % 3)
            }
        }

        impl From<u8> for CO {
            fn from(value: u8) -> Self {
                match value {
                    0 => Self::O,
                    1 => Self::Plus,
                    2 => Self::Minus,
                    _ => panic!("Value must be in 0..3"),
                }
            }
        }

        #[repr(u8)]
        #[allow(clippy::upper_case_acronyms)]
        #[derive(Debug, Clone, Copy, PartialEq)]
        pub(crate) enum Edge {
            UR = 0,
            UF = 1,
            UL = 2,
            UB = 3,
            DR = 4,
            DF = 5,
            DL = 6,
            DB = 7,
            RF = 8,
            LF = 9,
            LB = 10,
            RB = 11,
        }

        impl From<Edge> for u8 {
            fn from(edge: Edge) -> u8 {
                edge as u8
            }
        }

        impl From<u8> for Edge {
            fn from(value: u8) -> Self {
                match value {
                    0 => Self::UR,
                    1 => Self::UF,
                    2 => Self::UL,
                    3 => Self::UB,
                    4 => Self::DR,
                    5 => Self::DF,
                    6 => Self::DL,
                    7 => Self::DB,
                    8 => Self::RF,
                    9 => Self::LF,
                    10 => Self::LB,
                    11 => Self::RB,
                    _ => panic!("Value must be in 0..12"),
                }
            }
        }

        impl Piece for Edge {}

        #[repr(u8)]
        #[derive(Debug, Clone, Copy, PartialEq)]
        pub(crate) enum EO {
            Good = 0,
            Bad = 1,
        }

        impl EO {
            pub(crate) fn flip(&self) -> Self {
                if *self == Self::Good {
                    Self::Bad
                } else {
                    Self::Good
                }
            }
        }

        impl From<u8> for EO {
            fn from(value: u8) -> Self {
                match value {
                    0 => Self::Good,
                    1 => Self::Bad,
                    _ => panic!("Value must be in 0..2"),
                }
            }
        }

        pub(crate) trait Piece: Into<u8> + From<u8> {}
    }

    pub mod input {
        use super::{Cube, CubeError};
        use std::{array::from_fn, io};

        pub(crate) type Facelets = [String; 54];

        pub fn input_cube() -> Cube {
            loop {
                if let Ok(cube) = facelets_to_cube(input_facelets()) {
                    return cube;
                }
            }
        }

        fn facelets_to_cube(facelets: Facelets) -> Result<Cube, CubeError> {
            use super::pieces::{CO, Corner, EO, Edge};

            let mut facelets = facelets;
            clean_facelets(&mut facelets);
            let corner_colors = facelets_to_corner_colors(&facelets);
            let corner_permutation: [Corner; 8] = match (0..8)
                .map(|corner_index| {
                    match [
                        corner_colors[corner_index][0].as_str(),
                        corner_colors[corner_index][1].as_str(),
                        corner_colors[corner_index][2].as_str(),
                    ] {
                        ["w", "r", "g"] | ["r", "g", "w"] | ["g", "w", "r"] => Ok(Corner::URF),
                        ["w", "g", "o"] | ["g", "o", "w"] | ["o", "w", "g"] => Ok(Corner::ULF),
                        ["w", "o", "b"] | ["o", "b", "w"] | ["b", "w", "o"] => Ok(Corner::ULB),
                        ["w", "b", "r"] | ["b", "r", "w"] | ["r", "w", "b"] => Ok(Corner::URB),
                        ["y", "g", "r"] | ["g", "r", "y"] | ["r", "y", "g"] => Ok(Corner::DRF),
                        ["y", "o", "g"] | ["o", "g", "y"] | ["g", "y", "o"] => Ok(Corner::DLF),
                        ["y", "b", "o"] | ["b", "o", "y"] | ["o", "y", "b"] => Ok(Corner::DLB),
                        ["y", "r", "b"] | ["r", "b", "y"] | ["b", "y", "r"] => Ok(Corner::DRB),
                        _ => {
                            println!(
                                "{} {} {} (corner {})",
                                corner_colors[corner_index][0],
                                corner_colors[corner_index][1],
                                corner_colors[corner_index][2],
                                corner_index,
                            );
                            println!("Invalid cube: impossible corner");
                            Err(CubeError)
                        }
                    }
                })
                .collect::<Result<Vec<Corner>, CubeError>>()?
                .try_into()
            {
                Ok(corners) => corners,
                Err(_) => return Err(CubeError),
            };
            if (0..8).any(|i| corner_permutation[..i].contains(&corner_permutation[i])) {
                println!("Invalid cube: duplicate corner");
                for corner in &corner_permutation {
                    println!("{}", *corner as u8);
                }
                return Err(CubeError);
            }
            let co: [CO; 8] = from_fn(|corner_index| {
                for (facelet_index, facelet) in corner_colors[corner_index].iter().enumerate() {
                    if matches!(facelet.as_str(), "w" | "y") {
                        return CO::from(facelet_index as u8);
                    }
                }
                unreachable!("A previous match statement prevents impossible corners");
            });
            let edge_colors = facelets_to_edge_colors(&facelets);
            let edge_permutation: [Edge; 12] = match (0..12)
                .map(|edge_index| {
                    match [
                        edge_colors[edge_index][0].as_str(),
                        edge_colors[edge_index][1].as_str(),
                    ] {
                        ["w", "r"] | ["r", "w"] => Ok(Edge::UR),
                        ["w", "g"] | ["g", "w"] => Ok(Edge::UF),
                        ["w", "o"] | ["o", "w"] => Ok(Edge::UL),
                        ["w", "b"] | ["b", "w"] => Ok(Edge::UB),
                        ["y", "r"] | ["r", "y"] => Ok(Edge::DR),
                        ["y", "g"] | ["g", "y"] => Ok(Edge::DF),
                        ["y", "o"] | ["o", "y"] => Ok(Edge::DL),
                        ["y", "b"] | ["b", "y"] => Ok(Edge::DB),
                        ["g", "r"] | ["r", "g"] => Ok(Edge::RF),
                        ["g", "o"] | ["o", "g"] => Ok(Edge::LF),
                        ["b", "o"] | ["o", "b"] => Ok(Edge::LB),
                        ["b", "r"] | ["r", "b"] => Ok(Edge::RB),
                        _ => {
                            println!(
                                "{} {} (edge {})",
                                edge_colors[edge_index][0], edge_colors[edge_index][1], edge_index,
                            );
                            println!("Invalid cube: impossible edge");
                            Err(CubeError)
                        }
                    }
                })
                .collect::<Result<Vec<_>, _>>()?
                .try_into()
            {
                Ok(edges) => edges,
                Err(_) => return Err(CubeError),
            };
            if (0..12).any(|i| edge_permutation[..i].contains(&edge_permutation[i])) {
                println!("Invalid cube: duplicate edge");
                for edge in &edge_permutation {
                    println!("{}", *edge as u8);
                }
                return Err(CubeError);
            }
            if permutation_parity(&corner_permutation) != permutation_parity(&edge_permutation) {
                println!("Invalid cube: 2 pieces have been swapped");
                return Err(CubeError);
            }
            let eo: [EO; 12] = from_fn(|edge_index| {
                match edge_colors[edge_index]
                    .each_ref()
                    .map(|color| color.as_str())
                {
                    ["w", _] | ["y", _] => EO::Good,
                    [_, "w"] | [_, "y"] => EO::Bad,
                    ["g", _] | ["b", _] => EO::Good,
                    _ => EO::Bad,
                }
            });
            if !eo
                .iter()
                .map(|orientation| if *orientation == EO::Good { 0 } else { 1 })
                .sum::<u32>()
                .is_multiple_of(2)
            {
                println!("Invalid cube: flipped edge");
                return Err(CubeError);
            }
            let corner_twist_sum = co
                .map(|orientation| match orientation {
                    CO::O => 0,
                    CO::Plus => 1,
                    CO::Minus => 2,
                })
                .iter()
                .sum::<u32>();
            if !corner_twist_sum.is_multiple_of(3) {
                println!(
                    "Invalid cube: twisted corner (twisted {})",
                    match corner_twist_sum % 3 {
                        1 => "clockwise",
                        2 => "counterclockwise",
                        _ => unreachable!("mod 3 limits cases to 0–2, and 0 is a multiple of 3"),
                    }
                );
                return Err(CubeError);
            }
            Ok(Cube {
                corners: corner_permutation,
                co,
                edges: edge_permutation,
                eo,
            })
        }

        fn input_raw_facelets() -> Result<Facelets, CubeError> {
            let mut input: [String; 9] = Default::default();
            for line in &mut input {
                io::stdin().read_line(line).unwrap();
            }
            input
                .iter()
                .flat_map(|line| line.split_whitespace().map(str::to_owned))
                .collect::<Vec<String>>()
                .try_into()
                .map_err(|_| CubeError)
        }

        fn input_facelets() -> Facelets {
            loop {
                let raw_facelets = input_raw_facelets();
                if let Ok(facelets) = raw_facelets {
                    return facelets;
                }
                println!("Invalid cube");
            }
        }

        fn clean_facelets(facelets: &mut Facelets) {
            let center_mappings = [
                (facelets[4].clone(), "w"),
                (facelets[22].clone(), "o"),
                (facelets[25].clone(), "g"),
                (facelets[28].clone(), "r"),
                (facelets[31].clone(), "b"),
                (facelets[49].clone(), "y"),
            ];
            for facelet in facelets {
                for center_map in &center_mappings {
                    if *facelet == center_map.0 {
                        *facelet = center_map.1.to_string();
                        break;
                    }
                }
            }
        }

        fn facelets_to_corner_colors(facelets: &Facelets) -> [[String; 3]; 8] {
            from_fn(|corner_index| {
                from_fn(|facelet_index| {
                    facelets[CORNER_INDICES[corner_index][facelet_index]].clone()
                })
            })
        }

        fn facelets_to_edge_colors(facelets: &Facelets) -> [[String; 2]; 12] {
            from_fn(|edge_index| {
                from_fn(|facelet_index| facelets[EDGE_INDICES[edge_index][facelet_index]].clone())
            })
        }

        pub(crate) fn permutation_parity<T: super::pieces::Piece + Copy, const N: usize>(
            permutation: &[T; N],
        ) -> bool {
            let mut visited = [false; N];
            let mut cycles = 0usize;
            for i in 0..N {
                if !visited[i] {
                    cycles += 1;
                    let mut j = i;
                    while !visited[j] {
                        visited[j] = true;
                        j = permutation[j].into() as usize;
                    }
                }
            }
            !(N - cycles).is_multiple_of(2)
        }

        pub(crate) const CORNER_INDICES: [[usize; 3]; 8] = [
            [8, 15, 14],
            [6, 12, 11],
            [0, 9, 20],
            [2, 18, 17],
            [47, 38, 39],
            [45, 35, 36],
            [51, 44, 33],
            [53, 41, 42],
        ];

        pub(crate) const EDGE_INDICES: [[usize; 2]; 12] = [
            [5, 16],
            [7, 13],
            [3, 10],
            [1, 19],
            [50, 40],
            [46, 37],
            [48, 34],
            [52, 43],
            [26, 27],
            [24, 23],
            [32, 21],
            [30, 29],
        ];
    }
}
