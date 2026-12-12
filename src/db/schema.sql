CREATE TABLE "puzzle" (
    "id" INTEGER NOT NULL PRIMARY KEY AUTOINCREMENT,
    "puzzle_id" TEXT NOT NULL,
    "fen" TEXT NOT NULL,
    "moves" TEXT NOT NULL,
    "rating" INTEGER NOT NULL,
    "themes" TEXT NOT NULL
);

CREATE UNIQUE INDEX "puzzle_puzzle_id_key" ON "puzzle"("puzzle_id");
CREATE INDEX "puzzle_rating_idx" ON "puzzle"("rating");
