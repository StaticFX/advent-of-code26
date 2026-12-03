def count_squares(input: str) -> int:
    grid = input.strip().splitlines()
    rows = len(grid)

    count = 0

    for r, line in enumerate(grid):
        trees = []
        for c, ch in enumerate(line):
            if ch == "#":
                trees.append(c)

        for i, c1 in enumerate(trees):
            for c2 in trees[i + 1 :]:
                d = c2 - c1  # Seitenlänge
                if r + d < rows and grid[r + d][c1] == "#" and grid[r + d][c2] == "#":
                    count += 1

    return count

    
def count_squares_rotated(text: str) -> int:
    rows = text.strip().splitlines()
    tree_positions = {
        (row, col)
        for row, line in enumerate(rows)
        for col, cell in enumerate(line)
        if cell == "#"
    }
    tree_list = list(tree_positions)
    square_count = 0

    for index, (start_row, start_col) in enumerate(tree_list):
        for end_row, end_col in tree_list[index + 1:]:
            edge_row = end_row - start_row
            edge_col = end_col - start_col

            for offset_row, offset_col in ((-edge_col, edge_row), (edge_col, -edge_row)):
                corner_a = (start_row + offset_row, start_col + offset_col)
                corner_b = (end_row + offset_row, end_col + offset_col)
                if corner_a in tree_positions and corner_b in tree_positions:
                    square_count += 1

    return square_count // 4


with open("day3/input.txt") as f:
    print(count_squares_rotated(f.read()))
