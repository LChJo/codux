def budget(limit, page):
    if limit < 0 or not 1 <= page <= 65535:
        raise ValueError('invalid budget')
    return limit + page - 1 if limit else 0


class Ledger:
    def __init__(self, rows, limit):
        self.rows = rows
        self.limit = limit
        self.writes = 0
        self.start = 0

    @property
    def produced(self):
        return max(0, self.writes - self.rows + 1)

    @property
    def count(self):
        return self.produced - self.start

    def advance(self):
        self.writes += 1
        self.set_limit(self.limit)

    def set_limit(self, limit):
        if limit < 0:
            raise ValueError('negative limit')
        self.limit = limit
        self.start = max(self.start, self.produced - limit)

    def clear_history(self):
        self.start = self.produced

    def physical(self, logical, history):
        if not self.count <= history <= self.produced:
            raise ValueError('insufficient or inconsistent native history')
        if not 0 <= logical < self.count + self.rows:
            raise ValueError('outside logical window')
        return history - self.count + logical

    def window(self, offset, overscan):
        if overscan < 0:
            raise ValueError('negative overscan')
        top = self.count - max(0, min(offset, self.count))
        return range(max(0, top - overscan),
                     min(self.count + self.rows, top + self.rows + overscan))

    def active_input(self, logical, x, cols):
        if not self.count <= logical < self.count + self.rows or not 0 <= x < cols:
            raise ValueError('input outside active grid')
        return x, logical - self.count

    def selection(self, first, last, cols):
        (a, x), (b, z) = sorted((first, last))
        if not (0 <= a <= b < self.count + self.rows and 0 <= x < cols and 0 <= z < cols):
            raise ValueError('selection outside logical window')
        for y in range(a, b + 1):
            yield y, x if y == a else 0, z + 1 if y == b else cols
