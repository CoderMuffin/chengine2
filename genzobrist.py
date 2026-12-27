import random

random.seed(34289)

with open("src/game/zobrist/values.rs", "w") as f:
    f.writelines([
        f"pub const PIECE: [u64; {12*64}] = [{", ".join(str(random.randint(0, 2**64)) for i in range(12*64))}];\n",
        f"pub const MOVE: u64 = {random.randint(0, 2**64)};\n",
        f"pub const CASTLE: [u64; {16}] = [{", ".join(str(random.randint(0, 2**64)) for i in range(16))}];\n"
    ])
