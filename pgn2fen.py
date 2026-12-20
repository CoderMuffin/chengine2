import chess.pgn
import tqdm

pgns = []

with open("C:\\Users\\John\\Downloads\\lichess_db_standard_rated_2013-01.pgn") as f:
    while game := chess.pgn.read_game(f):
        pgns.append(game)
        if len(pgns) % 100 == 0:
            print(len(pgns), end="\r")

        if len(pgns) == 5000:
            break

with open("fens.txt", "w") as f:
    for game in tqdm.tqdm(pgns):
        mainline = list(game.mainline_moves())
        if len(mainline) < 15:
            continue

        board = game.board()
        for m in mainline[:12]:
            board.push(m)

        f.write(board.fen() + "\n")
