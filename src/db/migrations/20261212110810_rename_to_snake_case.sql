DROP INDEX "Puzzle_puzzleId_key";
DROP INDEX "Puzzle_rating_idx";

-- SQLite table names are case-insensitive, so a case-only rename needs an intermediate name.
ALTER TABLE "Puzzle" RENAME TO "puzzle_rename";
ALTER TABLE "puzzle_rename" RENAME TO "puzzle";
ALTER TABLE "puzzle" RENAME COLUMN "puzzleId" TO "puzzle_id";

CREATE UNIQUE INDEX "puzzle_puzzle_id_key" ON "puzzle"("puzzle_id");
CREATE INDEX "puzzle_rating_idx" ON "puzzle"("rating");
