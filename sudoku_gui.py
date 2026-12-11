import pygame
import sys
import asyncio
from concurrent.futures import ThreadPoolExecutor
from sudoku_generator import SudokuGenerator

# Initialize Pygame
pygame.init()

# Constants
WINDOW_WIDTH = 780
WINDOW_HEIGHT = 720
GRID_SIZE = 540
CELL_SIZE = GRID_SIZE // 9
MARGIN = 30
TOP_MARGIN = 20
KEYPAD_RADIUS = 23
KEYPAD_GAP = 10
KEYPAD_LEFT = MARGIN + GRID_SIZE + 24
KEYPAD_SIZE = KEYPAD_RADIUS * 6 + KEYPAD_GAP * 2
KEYPAD_TOP = TOP_MARGIN + (GRID_SIZE - KEYPAD_SIZE) // 2
MODE_BUTTON_TOP = KEYPAD_TOP + KEYPAD_SIZE + 16
MODE_BUTTON_HEIGHT = 40

# Colors
WHITE = (255, 255, 255)
BLACK = (0, 0, 0)
GRAY = (200, 200, 200)
DARK_GRAY = (100, 100, 100)
DARK_BLUE = (0, 0, 150)
BLUE = (0, 0, 255)
RED = (255, 0, 0)
GREEN = (0, 120, 60)
LIGHT_BLUE = (200, 200, 255)
LIGHT_RED = (255, 200, 200)
LIGHT_GREEN = (200, 255, 200)
RELATED_BLUE = (235, 242, 255)
GRID_LINE = (55, 65, 81)
KEYPAD_BUTTON = (239, 242, 246)
COMPLETED_BUTTON = (220, 237, 224)
COMPLETED_BORDER = (125, 160, 132)

class SudokuGUI:
    def __init__(self):
        self.screen = pygame.display.set_mode((WINDOW_WIDTH, WINDOW_HEIGHT))
        pygame.display.set_caption("Sudoku Generator")
        self.font = pygame.font.SysFont('Arial', 36)
        self.small_font = pygame.font.SysFont('Arial', 20)
        self.help_font = pygame.font.SysFont('Arial', 16)
        self.keypad_font = pygame.font.SysFont('Arial', 25)
        
        self.generator = SudokuGenerator()
        self.selected = None
        self.user_board = [[0 for _ in range(9)] for _ in range(9)]
        self.original_board = [[0 for _ in range(9)] for _ in range(9)]
        self.pencil_marks = [[set() for _ in range(9)] for _ in range(9)]
        self.error_cells = set()
        self.highlighted_cells = set()
        self.highlighted_number = 0
        self.highlight_mode = False
        self.solved = False
        self.pencil_mode = False
        self.mistakes = 0
        self.hints_used = 0
        self.status_message = "Select a cell and enter a number"
        self.started_at = pygame.time.get_ticks()
        self.finished_at = None
        self.button_rects = []
        self.number_buttons = []
        self.generation_executor = ThreadPoolExecutor(max_workers=1, thread_name_prefix="sudoku-generator")
        self.generation_future = None
        self.next_game = None
        self.pending_new_game = False
        self.mode_button_rect = pygame.Rect(
            KEYPAD_LEFT, MODE_BUTTON_TOP, KEYPAD_SIZE, MODE_BUTTON_HEIGHT
        )
        
        self.new_game()

    def new_game(self):
        if self.generator.solution is None:
            generator, puzzle = self.generate_game()
            self.install_game(generator, puzzle)
            self.start_background_generation()
            return

        self.collect_background_game()
        if self.next_game is None:
            self.pending_new_game = True
            self.status_message = "Preparing the next puzzle..."
            return

        self.activate_next_game()

    @staticmethod
    def generate_game():
        generator = SudokuGenerator()
        puzzle = generator.generate_puzzle()
        return generator, [row[:] for row in puzzle]

    def install_game(self, generator, puzzle):
        self.generator = generator
        self.original_board = [row[:] for row in puzzle]
        self.user_board = [row[:] for row in puzzle]
        self.pencil_marks = [[set() for _ in range(9)] for _ in range(9)]
        self.error_cells = set()
        self.highlighted_cells = set()
        self.highlighted_number = 0
        self.highlight_mode = False
        self.solved = False
        self.selected = None
        self.mistakes = 0
        self.hints_used = 0
        self.status_message = "New puzzle — good luck!"
        self.started_at = pygame.time.get_ticks()
        self.finished_at = None

    def start_background_generation(self):
        if self.generation_future is None and self.next_game is None:
            self.generation_future = self.generation_executor.submit(self.generate_game)

    def collect_background_game(self):
        if self.generation_future is None or not self.generation_future.done():
            return
        try:
            self.next_game = self.generation_future.result()
            self.generation_future = None
        except Exception:
            self.generation_future = None
            self.status_message = "Could not prepare a puzzle; trying again..."
            self.start_background_generation()

    def activate_next_game(self):
        generator, puzzle = self.next_game
        self.next_game = None
        self.pending_new_game = False
        self.install_game(generator, puzzle)
        self.start_background_generation()

    def update_background_generation(self):
        self.collect_background_game()
        if self.pending_new_game and self.next_game is not None:
            self.activate_next_game()

    def reset_game(self):
        """Restore the current puzzle without generating a new one."""
        self.pending_new_game = False
        self.user_board = [row[:] for row in self.original_board]
        self.pencil_marks = [[set() for _ in range(9)] for _ in range(9)]
        self.error_cells = set()
        self.highlighted_cells = set()
        self.highlighted_number = 0
        self.highlight_mode = False
        self.solved = False
        self.mistakes = 0
        self.hints_used = 0
        self.status_message = "Puzzle reset"
        self.started_at = pygame.time.get_ticks()
        self.finished_at = None

    def elapsed_seconds(self):
        end_time = self.finished_at if self.finished_at is not None else pygame.time.get_ticks()
        return max(0, (end_time - self.started_at) // 1000)

    def related_cells(self):
        if self.selected is None:
            return set()
        row, col = self.selected
        cells = {
            (r, c)
            for r in range(9)
            for c in range(9)
            if r == row or c == col or (r // 3 == row // 3 and c // 3 == col // 3)
        }
        cells.discard((row, col))
        return cells

    def finish_if_complete(self):
        if all(value != 0 for row in self.user_board for value in row):
            self.check_solution()

    def remove_peer_pencil_marks(self, row, col, number):
        peers = {
            (row, peer_col)
            for peer_col in range(9)
        }
        peers.update((peer_row, col) for peer_row in range(9))

        box_row = (row // 3) * 3
        box_col = (col // 3) * 3
        peers.update(
            (peer_row, peer_col)
            for peer_row in range(box_row, box_row + 3)
            for peer_col in range(box_col, box_col + 3)
        )
        peers.discard((row, col))

        for peer_row, peer_col in peers:
            self.pencil_marks[peer_row][peer_col].discard(number)

    def update_highlights(self):
        self.highlighted_cells = set()
        if self.highlight_mode and self.highlighted_number != 0:
            for r in range(9):
                for c in range(9):
                    if self.user_board[r][c] == self.highlighted_number:
                        self.highlighted_cells.add((r, c))

    def toggle_number_highlight(self):
        number = 0
        if self.selected is not None:
            row, col = self.selected
            number = self.user_board[row][col]

        self.toggle_highlight_number(number)

    def toggle_highlight_number(self, number):
        if number == 0 or (self.highlight_mode and number == self.highlighted_number):
            self.highlight_mode = False
            self.highlighted_number = 0
        else:
            self.highlight_mode = True
            self.highlighted_number = number
        self.update_highlights()

    def select_highlight_number(self, number):
        self.highlight_mode = True
        self.highlighted_number = number
        self.update_highlights()

    def number_is_complete(self, number):
        if self.generator.solution is None:
            return False
        correctly_placed = sum(
            self.user_board[row][col] == number
            and self.generator.solution[row][col] == number
            for row in range(9)
            for col in range(9)
        )
        return correctly_placed == 9

    def draw_number_pad(self):
        self.number_buttons = []
        keypad_center_x = KEYPAD_LEFT + KEYPAD_SIZE // 2
        label = self.small_font.render("NUMBERS", True, DARK_GRAY)
        self.screen.blit(label, label.get_rect(center=(keypad_center_x, KEYPAD_TOP - 24)))

        for number in range(1, 10):
            index = number - 1
            row, col = divmod(index, 3)
            center = (
                KEYPAD_LEFT + KEYPAD_RADIUS + col * (KEYPAD_RADIUS * 2 + KEYPAD_GAP),
                KEYPAD_TOP + KEYPAD_RADIUS + row * (KEYPAD_RADIUS * 2 + KEYPAD_GAP),
            )
            completed = self.number_is_complete(number)
            active = self.highlight_mode and self.highlighted_number == number
            fill = COMPLETED_BUTTON if completed else (GRAY if active else KEYPAD_BUTTON)
            border = DARK_BLUE if active else (COMPLETED_BORDER if completed else DARK_GRAY)
            pygame.draw.circle(self.screen, fill, center, KEYPAD_RADIUS)
            pygame.draw.circle(self.screen, border, center, KEYPAD_RADIUS, 4 if active else 2)

            number_surf = self.keypad_font.render(str(number), True, DARK_GRAY if completed else BLACK)
            self.screen.blit(number_surf, number_surf.get_rect(center=center))
            self.number_buttons.append((center, number))

    def draw_mode_button(self):
        hovered = self.mode_button_rect.collidepoint(pygame.mouse.get_pos())
        fill = GRAY if hovered else (LIGHT_BLUE if self.pencil_mode else KEYPAD_BUTTON)
        border = DARK_BLUE if self.pencil_mode else DARK_GRAY
        pygame.draw.rect(self.screen, fill, self.mode_button_rect, border_radius=8)
        pygame.draw.rect(self.screen, border, self.mode_button_rect, 2, border_radius=8)

        mode_label = "Pencil mode" if self.pencil_mode else "Pen mode"
        text = self.small_font.render(mode_label, True, BLACK)
        self.screen.blit(text, text.get_rect(center=self.mode_button_rect.center))

    def handle_number_button_click(self, pos):
        x, y = pos
        for center, number in self.number_buttons:
            dx = x - center[0]
            dy = y - center[1]
            if dx * dx + dy * dy <= KEYPAD_RADIUS * KEYPAD_RADIUS:
                if not self.number_is_complete(number):
                    self.select_highlight_number(number)
                return True
        return False

    def draw_grid(self):
        related = self.related_cells()
        # Draw cells
        for i in range(9):
            for j in range(9):
                x = MARGIN + j * CELL_SIZE
                y = TOP_MARGIN + i * CELL_SIZE
                
                # Background color
                color = RELATED_BLUE if (i, j) in related else WHITE
                if (i, j) in self.error_cells:
                    color = LIGHT_RED
                elif (i, j) in self.highlighted_cells:
                    color = GRAY
                elif self.selected == (i, j):
                    color = LIGHT_BLUE
                
                pygame.draw.rect(self.screen, color, (x, y, CELL_SIZE, CELL_SIZE))
                
                # Draw value or pencil marks
                val = self.user_board[i][j]
                if val != 0:
                    color = BLACK if self.original_board[i][j] != 0 else DARK_BLUE
                    if self.solved and self.original_board[i][j] == 0:
                        color = GREEN
                        
                    text = self.font.render(str(val), True, color)
                    text_rect = text.get_rect(center=(x + CELL_SIZE // 2, y + CELL_SIZE // 2))
                    self.screen.blit(text, text_rect)
                else:
                    # Draw pencil marks
                    marks = self.pencil_marks[i][j]
                    if marks:
                        sub_cell_size = CELL_SIZE // 3
                        for mark in marks:
                            r = (mark - 1) // 3
                            c = (mark - 1) % 3
                            mark_x = x + c * sub_cell_size + sub_cell_size // 2
                            mark_y = y + r * sub_cell_size + sub_cell_size // 2
                            
                            text = self.small_font.render(
                                str(mark),
                                True,
                                BLUE if self.highlight_mode and mark == self.highlighted_number else DARK_GRAY
                            )
                            text_rect = text.get_rect(center=(mark_x, mark_y))
                            self.screen.blit(text, text_rect)

        # Draw lines
        for i in range(10):
            thickness = 4 if i % 3 == 0 else 1
            # Horizontal
            pygame.draw.line(self.screen, GRID_LINE,
                           (MARGIN, TOP_MARGIN + i * CELL_SIZE), 
                           (MARGIN + GRID_SIZE, TOP_MARGIN + i * CELL_SIZE), thickness)
            # Vertical
            pygame.draw.line(self.screen, GRID_LINE,
                           (MARGIN + i * CELL_SIZE, TOP_MARGIN), 
                           (MARGIN + i * CELL_SIZE, TOP_MARGIN + GRID_SIZE), thickness)

    def draw_stats(self):
        elapsed = self.elapsed_seconds()
        minutes, seconds = divmod(elapsed, 60)
        stats = f"Time  {minutes:02}:{seconds:02}       Mistakes  {self.mistakes}       Hints  {self.hints_used}"
        text = self.small_font.render(stats, True, DARK_GRAY)
        self.screen.blit(text, text.get_rect(center=(MARGIN + GRID_SIZE // 2, TOP_MARGIN + GRID_SIZE + 16)))

    def draw_buttons(self):
        button_y = TOP_MARGIN + GRID_SIZE + 40
        button_width = 94
        button_height = 38
        spacing = 8
        
        buttons = [
            ("New", self.new_game),
            ("Check", self.check_solution),
            ("Hint", self.give_hint),
            ("Reset", self.reset_game),
            ("Solve", self.solve_game)
        ]
        
        buttons_width = len(buttons) * button_width + (len(buttons) - 1) * spacing
        start_x = MARGIN + (GRID_SIZE - buttons_width) // 2
        
        self.button_rects = []
        for i, (text, action) in enumerate(buttons):
            x = start_x + i * (button_width + spacing)
            rect = pygame.Rect(x, button_y, button_width, button_height)
            self.button_rects.append((rect, action))
            
            button_color = LIGHT_BLUE if rect.collidepoint(pygame.mouse.get_pos()) else GRAY
            pygame.draw.rect(self.screen, button_color, rect)
            pygame.draw.rect(self.screen, BLACK, rect, 2)
            
            text_surf = self.small_font.render(text, True, BLACK)
            text_rect = text_surf.get_rect(center=rect.center)
            self.screen.blit(text_surf, text_rect)

        help_lines = (
            "Space: switch input  •  arrows: move",
            "H: hint  •  C: check  •  R: reset  •  N: new",
        )
        help_top = button_y + button_height + 10
        for line_number, help_text in enumerate(help_lines):
            help_surf = self.help_font.render(help_text, True, DARK_GRAY)
            help_rect = help_surf.get_rect(
                center=(MARGIN + GRID_SIZE // 2, help_top + line_number * 18)
            )
            self.screen.blit(help_surf, help_rect)

        status_color = GREEN if self.solved else DARK_BLUE
        status_surf = self.small_font.render(self.status_message, True, status_color)
        status_rect = status_surf.get_rect(center=(MARGIN + GRID_SIZE // 2, WINDOW_HEIGHT - 12))
        self.screen.blit(status_surf, status_rect)

    def check_solution(self):
        self.error_cells = set()
        empty_cells = 0
        for i in range(9):
            for j in range(9):
                val = self.user_board[i][j]
                if val == 0:
                    empty_cells += 1
                elif val != self.generator.solution[i][j]:
                    self.error_cells.add((i, j))
        
        if empty_cells:
            self.status_message = f"{empty_cells} cell{'s' if empty_cells != 1 else ''} left to fill"
        elif self.error_cells:
            self.status_message = "Some numbers are incorrect — check the red cells"
        else:
            self.solved = True
            self.finished_at = pygame.time.get_ticks()
            self.status_message = "Puzzle solved! Great work!"

    def solve_game(self):
        if self.generator.solution:
            self.user_board = [row[:] for row in self.generator.solution]
            self.solved = True
            self.error_cells = set()
            self.finished_at = pygame.time.get_ticks()
            self.status_message = "Solution revealed"

    def give_hint(self):
        if self.solved or self.selected is None:
            self.status_message = "Select an empty cell to get a hint"
            return
        row, col = self.selected
        if self.original_board[row][col] != 0 or self.user_board[row][col] != 0:
            self.status_message = "Choose an empty cell for a hint"
            return
        self.user_board[row][col] = self.generator.solution[row][col]
        self.pencil_marks[row][col].clear()
        self.remove_peer_pencil_marks(row, col, self.user_board[row][col])
        self.error_cells.discard((row, col))
        self.hints_used += 1
        self.status_message = "Hint revealed"
        self.finish_if_complete()

    def handle_click(self, pos):
        x, y = pos

        if self.mode_button_rect.collidepoint(pos):
            self.toggle_pencil_mode()
            return

        if self.handle_number_button_click(pos):
            return
        
        # Check grid click
        if (MARGIN <= x < MARGIN + GRID_SIZE and
            TOP_MARGIN <= y < TOP_MARGIN + GRID_SIZE):
            col = (x - MARGIN) // CELL_SIZE
            row = (y - TOP_MARGIN) // CELL_SIZE
            self.selected = (row, col)
            self.update_highlights()
            return

        # Check button click
        for rect, action in self.button_rects:
            if rect.collidepoint(pos):
                action()
                return
        
        self.selected = None
        self.update_highlights()

    def set_selection(self, pos):
        self.selected = (max(0, min(pos[0], 8)), max(0, min(pos[1], 8)))
        self.update_highlights()

    def move_selection(self, dir):
        if self.selected:
            self.set_selection( (self.selected[0] + dir[0], self.selected[1] + dir[1]) )

    def number_from_key(self, key):
        if pygame.K_1 <= key <= pygame.K_9:
            return key - pygame.K_0
        if pygame.K_KP1 <= key <= pygame.K_KP9:
            return key - pygame.K_KP1 + 1
        return 0

    def handle_key(self, key, modifiers=0):
        number = self.number_from_key(key)
        if modifiers & pygame.KMOD_CTRL and number:
            self.toggle_highlight_number(number)
            return

        if key == pygame.K_ESCAPE:
            self.selected = None
            self.update_highlights()
            return
        if key == pygame.K_SPACE:
            self.toggle_pencil_mode()
            return
        if key == pygame.K_n:
            self.new_game()
            return
        if key == pygame.K_r:
            self.reset_game()
            return
        if key == pygame.K_h:
            self.give_hint()
            return
        if key == pygame.K_c:
            self.check_solution()
            return

        if self.selected and not self.solved:
            row, col = self.selected
            if self.original_board[row][col] == 0:
                if number > 0:
                    if self.pencil_mode:
                        if number in self.pencil_marks[row][col]:
                            self.pencil_marks[row][col].remove(number)
                        else:
                            self.pencil_marks[row][col].add(number)
                    elif self.user_board[row][col] != number:
                        self.user_board[row][col] = number
                        self.pencil_marks[row][col].clear()
                        if number == self.generator.solution[row][col]:
                            self.error_cells.discard((row, col))
                            self.remove_peer_pencil_marks(row, col, number)
                            self.status_message = "Correct"
                        else:
                            self.error_cells.add((row, col))
                            self.mistakes += 1
                            self.status_message = "That number is incorrect"
                        self.update_highlights()
                        self.finish_if_complete()
                
                elif key in (pygame.K_BACKSPACE, pygame.K_DELETE):
                    self.user_board[row][col] = 0
                    self.error_cells.discard((row, col))
                    self.update_highlights()
                    self.status_message = "Number cleared"
            
            if key == pygame.K_q:
                row, col = self.selected
                val = max(self.user_board[row][col], self.original_board[row][col])
                if val > 0:
                    # Remove from row and col
                    for k in range(9):
                        if val in self.pencil_marks[row][k]:
                            self.pencil_marks[row][k].remove(val)
                        if val in self.pencil_marks[k][col]:
                            self.pencil_marks[k][col].remove(val)
                    
                    # Remove from 3x3 square
                    start_row, start_col = 3 * (row // 3), 3 * (col // 3)
                    for r in range(start_row, start_row + 3):
                        for c in range(start_col, start_col + 3):
                            if val in self.pencil_marks[r][c]:
                                self.pencil_marks[r][c].remove(val)

        if key == pygame.K_RIGHT or key == pygame.K_d:
            self.move_selection((0, 1))
        elif key == pygame.K_LEFT or key == pygame.K_a:
            self.move_selection((0, -1))
        elif key == pygame.K_DOWN or key == pygame.K_s:
            self.move_selection((1, 0))
        elif key == pygame.K_UP or key == pygame.K_w:
            self.move_selection((-1, 0))

    def toggle_pencil_mode(self):
        self.pencil_mode = not self.pencil_mode

    async def run(self):
        running = True
        while running:
            self.update_background_generation()
            for event in pygame.event.get():
                if event.type == pygame.QUIT:
                    running = False
                elif event.type == pygame.MOUSEBUTTONDOWN:
                    self.handle_click(event.pos)
                elif event.type == pygame.KEYDOWN:
                    if event.key == pygame.K_LSHIFT or event.key == pygame.K_RSHIFT:
                        self.toggle_number_highlight()
                    else:
                        self.handle_key(event.key, event.mod)

            self.screen.fill(WHITE)
            self.draw_grid()
            self.draw_stats()
            self.draw_number_pad()
            self.draw_mode_button()
            self.draw_buttons()
            pygame.display.flip()
            await asyncio.sleep(0)

        self.generation_executor.shutdown(wait=False, cancel_futures=True)
        pygame.quit()
        sys.exit()

if __name__ == "__main__":
    app = SudokuGUI()
    asyncio.run(app.run())
