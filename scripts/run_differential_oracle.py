#!/usr/bin/env python3
"""Run independent multi-case differential checks for 50 core algorithms.

Every algorithm below has two completely separate implementations:

* ``scripts/differential/<name>.eng`` -- a pure-English program whose input
  literals are rendered from the case data, and
* a pure-Python reference function in this file, written independently of the
  compiler and its standard library.

Each algorithm contributes seven deterministic edge cases and seven seeded
random cases. Every rendered program is executed through both ``tc interp``
and ``tc run`` (the static zero-libc ELF64 path), and the exact stdout bytes
must match the Python reference. The suite therefore exercises 700 distinct
program fixtures and 1,400 compiler/runtime executions.

The generated programs never contain a recorded answer: only input literals
are substituted into the prose template. The oracle computes the expected
output from those inputs.
"""

from __future__ import annotations

import argparse
import math
import os
import random
import re
import subprocess
import sys
import tempfile
from collections import Counter
from concurrent.futures import ThreadPoolExecutor
from dataclasses import dataclass
from pathlib import Path
from typing import Callable

SCRIPT_DIR = Path(__file__).resolve().parent
sys.path.insert(0, str(SCRIPT_DIR))
from run_leetcode_mbt import check_pure_english  # noqa: E402

ROOT = SCRIPT_DIR.parent
TEMPLATE_DIR = SCRIPT_DIR / "differential"
DEFAULT_TC = ROOT / "target" / "release" / "tc"
SEED = 20261208
EDGE_CASES = 7
RANDOM_CASES = 7


# ---------------------------------------------------------------------------
# Rendering helpers
# ---------------------------------------------------------------------------


def lines(*values: object) -> str:
    """Render one value per line, preserving empty strings as blank lines."""
    return "".join(f"{value}\n" for value in values)


def eng_bool(value: bool) -> str:
    return "true" if value else "false"


def eng_join(items: list[str]) -> str:
    if not items:
        raise ValueError("cannot render an empty item list in prose")
    if len(items) == 1:
        return items[0]
    if len(items) == 2:
        return f"{items[0]} and {items[1]}"
    return ", ".join(items[:-1]) + f", and {items[-1]}"


def eng_numbers(values: list[int]) -> str:
    return eng_join([str(value) for value in values])


def eng_string(value: str) -> str:
    escaped = value.replace("\\", "\\\\").replace('"', '\\"')
    return f'"{escaped}"'


def decl_numbers(values: list[int]) -> str:
    if not values:
        return "an empty list of whole numbers"
    return "a list of " + eng_numbers(values)


def decl_words(values: list[str]) -> str:
    if not values:
        return "an empty list of text"
    return "a list of " + eng_join([eng_string(value) for value in values])


def decl_brackets(values: str) -> str:
    return eng_string(values)


@dataclass(frozen=True)
class Case:
    inputs: dict[str, str]
    expected: str


@dataclass(frozen=True)
class Algorithm:
    name: str
    category: str
    template: str
    build: Callable[[random.Random], list[Case]]


def sample_excluding(
    rng: random.Random, low: int, high: int, count: int, excluded: set[int]
) -> list[int]:
    pool = [value for value in range(low, high + 1) if value not in excluded]
    return rng.sample(pool, count)


# ---------------------------------------------------------------------------
# Reference oracles
# ---------------------------------------------------------------------------


def oracle_two_sum(nums: list[int], target: int) -> str:
    for first in range(len(nums)):
        for second in range(first + 1, len(nums)):
            if nums[first] + nums[second] == target:
                return lines(first, second)
    return ""


def oracle_maximum_subarray(nums: list[int]) -> str:
    best = current = nums[0]
    for value in nums[1:]:
        current = max(value, current + value)
        best = max(best, current)
    return lines(best)


def oracle_remove_element(nums: list[int], value: int) -> str:
    kept = [item for item in nums if item != value]
    return lines(len(kept), *kept)


def oracle_remove_duplicates(nums: list[int]) -> str:
    unique = list(dict.fromkeys(nums))
    return lines(len(unique), *unique)


def oracle_best_time(prices: list[int]) -> str:
    cheapest = prices[0]
    best = 0
    for price in prices[1:]:
        best = max(best, price - cheapest)
        cheapest = min(cheapest, price)
    return lines(best)


def oracle_move_zeroes(nums: list[int]) -> str:
    nonzero = [value for value in nums if value != 0]
    zeros = [0] * (len(nums) - len(nonzero))
    return lines(*(nonzero + zeros))


def oracle_container_water(heights: list[int]) -> str:
    best = 0
    for first in range(len(heights)):
        for second in range(first + 1, len(heights)):
            area = (second - first) * min(heights[first], heights[second])
            best = max(best, area)
    return lines(best)


def oracle_pivot(nums: list[int]) -> str:
    total = sum(nums)
    left = 0
    for index, value in enumerate(nums):
        if left == total - left - value:
            return lines(index)
        left += value
    return lines(-1)


def oracle_plus_one(digits: list[int]) -> str:
    value = 0
    for digit in digits:
        value = value * 10 + digit
    value += 1
    return lines(*[int(character) for character in str(value)])


def oracle_majority(nums: list[int]) -> str:
    return lines(Counter(nums).most_common(1)[0][0])


def oracle_palindrome_text(word: str) -> str:
    return lines(eng_bool(word == word[::-1]))


def oracle_reverse_text(word: str) -> str:
    return lines(word[::-1])


def oracle_subsequence(source: str, target: str) -> str:
    spot = 0
    for character in target:
        if spot < len(source) and source[spot] == character:
            spot += 1
    return lines(eng_bool(spot == len(source)))


def oracle_squares(nums: list[int]) -> str:
    return lines(*sorted(value * value for value in nums))


def oracle_binary_search(nums: list[int], target: int) -> str:
    try:
        return lines(nums.index(target))
    except ValueError:
        return lines(-1)


def oracle_search_insert(nums: list[int], target: int) -> str:
    position = 0
    while position < len(nums) and nums[position] < target:
        position += 1
    return lines(position)


def oracle_sqrt(value: int) -> str:
    return lines(math.isqrt(value))


def oracle_climbing_stairs(target: int) -> str:
    first, second = 1, 1
    for _ in range(target - 1):
        first, second = second, first + second
    return lines(second)


def oracle_fibonacci(count: int) -> str:
    first, second = 0, 1
    for _ in range(count):
        first, second = second, first + second
    return lines(first)


def oracle_house_robber(houses: list[int]) -> str:
    before = recent = 0
    for value in houses:
        current = max(recent, before + value)
        before, recent = recent, current
    return lines(recent)


def oracle_coin_change(coins: list[int], amount: int) -> str:
    impossible = amount + 1
    dp = [impossible] * (amount + 1)
    dp[0] = 0
    for value in range(1, amount + 1):
        for coin in coins:
            if coin <= value:
                dp[value] = min(dp[value], dp[value - coin] + 1)
    return lines(-1 if dp[amount] == impossible else dp[amount])


def oracle_edit_distance(first: str, second: str) -> str:
    rows, columns = len(first), len(second)
    table = [[0] * (columns + 1) for _ in range(rows + 1)]
    for row in range(rows + 1):
        table[row][0] = row
    for column in range(columns + 1):
        table[0][column] = column
    for row in range(1, rows + 1):
        for column in range(1, columns + 1):
            if first[row - 1] == second[column - 1]:
                table[row][column] = table[row - 1][column - 1]
            else:
                table[row][column] = 1 + min(
                    table[row - 1][column],
                    table[row][column - 1],
                    table[row - 1][column - 1],
                )
    return lines(table[rows][columns])


def oracle_lcs(first: str, second: str) -> str:
    rows, columns = len(first), len(second)
    table = [[0] * (columns + 1) for _ in range(rows + 1)]
    for row in range(1, rows + 1):
        for column in range(1, columns + 1):
            if first[row - 1] == second[column - 1]:
                table[row][column] = table[row - 1][column - 1] + 1
            else:
                table[row][column] = max(
                    table[row - 1][column], table[row][column - 1]
                )
    return lines(table[rows][columns])


def oracle_partition_subset(nums: list[int]) -> str:
    total = sum(nums)
    if total % 2:
        return lines("false")
    target = total // 2
    reachable = [False] * (target + 1)
    reachable[0] = True
    for number in nums:
        for value in range(target, number - 1, -1):
            if reachable[value - number]:
                reachable[value] = True
    return lines(eng_bool(reachable[target]))


def oracle_min_cost_stairs(costs: list[int]) -> str:
    size = len(costs)
    best = [0] * (size + 1)
    for step in range(2, size + 1):
        best[step] = min(
            best[step - 1] + costs[step - 1],
            best[step - 2] + costs[step - 2],
        )
    return lines(best[size])


def oracle_unique_paths(rows: int, cols: int) -> str:
    return lines(math.comb(rows + cols - 2, rows - 1))


def oracle_min_path_sum(rows: int, cols: int, grid: list[int]) -> str:
    table = [0] * len(grid)
    for position, value in enumerate(grid):
        row, column = divmod(position, cols)
        if row == 0 and column == 0:
            table[position] = value
        elif row == 0:
            table[position] = table[position - 1] + value
        elif column == 0:
            table[position] = table[position - cols] + value
        else:
            table[position] = min(
                table[position - 1], table[position - cols]
            ) + value
    return lines(table[-1])


def oracle_rotting_oranges(grid: list[int]) -> str:
    rows, cols = 3, 3
    fresh = sum(1 for value in grid if value == 1)
    queue = [index for index, value in enumerate(grid) if value == 2]
    distance = [0] * len(grid)
    head = 0
    while head < len(queue):
        node = queue[head]
        head += 1
        row, column = divmod(node, cols)
        for row_delta, column_delta in ((-1, 0), (1, 0), (0, -1), (0, 1)):
            next_row = row + row_delta
            next_column = column + column_delta
            if not (0 <= next_row < rows and 0 <= next_column < cols):
                continue
            target = next_row * cols + next_column
            if grid[target] == 1:
                grid[target] = 2
                distance[target] = distance[node] + 1
                queue.append(target)
                fresh -= 1
    if fresh:
        return lines(-1)
    return lines(max(distance) if distance else 0)


def oracle_valid_anagram(first: str, second: str) -> str:
    return lines(eng_bool(sorted(first) == sorted(second)))


def oracle_longest_common_prefix(words: list[str]) -> str:
    prefix = words[0]
    for word in words[1:]:
        limit = min(len(prefix), len(word))
        index = 0
        while index < limit and prefix[index] == word[index]:
            index += 1
        prefix = prefix[:index]
    return lines(prefix)


def oracle_length_last_word(text: str) -> str:
    return lines(len(text.split()[-1]))


def oracle_add_binary(first: str, second: str) -> str:
    return lines(bin(int(first, 2) + int(second, 2))[2:])


def oracle_fizz_buzz(count: int) -> str:
    output = []
    for number in range(1, count + 1):
        if number % 15 == 0:
            output.append("FizzBuzz")
        elif number % 3 == 0:
            output.append("Fizz")
        elif number % 5 == 0:
            output.append("Buzz")
        else:
            output.append(str(number))
    return lines(*output)


def oracle_palindrome_number(value: int) -> str:
    return lines(eng_bool(value >= 0 and str(value) == str(value)[::-1]))


def oracle_reverse_integer(value: int) -> str:
    sign = -1 if value < 0 else 1
    reversed_value = int(str(abs(value))[::-1])
    return lines(reversed_value * sign)


def oracle_add_digits(value: int) -> str:
    while value >= 10:
        value = sum(int(character) for character in str(value))
    return lines(value)


def oracle_ugly_number(value: int) -> str:
    if value < 1:
        return lines("false")
    for factor in (2, 3, 5):
        while value > 1 and value % factor == 0:
            value //= factor
    return lines(eng_bool(value == 1))


def oracle_happy_number(value: int) -> str:
    seen = set()
    while value != 1 and value not in seen:
        seen.add(value)
        value = sum(int(character) ** 2 for character in str(value))
    return lines(eng_bool(value == 1))


def oracle_power_of_two(value: int) -> str:
    return lines(eng_bool(value > 0 and value & (value - 1) == 0))


def oracle_single_number(nums: list[int]) -> str:
    answer = 0
    for value in nums:
        answer ^= value
    return lines(answer)


def oracle_number_of_1_bits(value: int) -> str:
    return lines(bin(value).count("1"))


def oracle_missing_number(nums: list[int]) -> str:
    size = len(nums)
    return lines(size * (size + 1) // 2 - sum(nums))


def oracle_counting_bits(limit: int) -> str:
    return lines(*[bin(value).count("1") for value in range(limit + 1)])


def oracle_valid_parentheses(word: str) -> str:
    pairs = {")": "(", "]": "[", "}": "{"}
    stack = []
    valid = True
    for symbol in word:
        if symbol in "([{":
            stack.append(symbol)
        elif symbol in pairs:
            if not stack or stack.pop() != pairs[symbol]:
                valid = False
        else:
            valid = False
    return lines(eng_bool(valid and not stack))


def oracle_selection_sort(nums: list[int]) -> str:
    return lines(*sorted(nums))


def oracle_sort_by_parity(nums: list[int]) -> str:
    return lines(*([value for value in nums if value % 2 == 0] + [
        value for value in nums if value % 2 != 0
    ]))


def oracle_reverse_list(nums: list[int]) -> str:
    return lines(*reversed(nums))


def oracle_merge_lists(first: list[int], second: list[int]) -> str:
    return lines(*sorted(first + second))


def oracle_center_star(size: int, edges: list[int]) -> str:
    counts = [0] * size
    for node in edges:
        counts[node] += 1
    for node, count in enumerate(counts):
        if count == size - 1:
            return lines(node)
    return lines(-1)


def oracle_path_exists(
    size: int, edges: list[int], source: int, destination: int
) -> str:
    links = [[] for _ in range(size)]
    for index in range(0, len(edges), 2):
        first, second = edges[index], edges[index + 1]
        links[first].append(second)
        links[second].append(first)
    seen = {source}
    queue = [source]
    head = 0
    while head < len(queue):
        node = queue[head]
        head += 1
        for neighbor in links[node]:
            if neighbor not in seen:
                seen.add(neighbor)
                queue.append(neighbor)
    return lines(eng_bool(destination in seen))


# ---------------------------------------------------------------------------
# Case builders
# ---------------------------------------------------------------------------


def two_sum_cases(rng: random.Random) -> list[Case]:
    deterministic = [
        ([2, 7, 11, 15], 9),
        ([3, 2, 4], 6),
        ([3, 3], 6),
        ([-1, -2, -3, -4], -6),
        ([0, 4, 3, 0], 0),
        ([1, 5, 9, 12], 14),
        ([10, -2, 3, 7], 8),
    ]
    cases = [
        Case(
            {"numbers": decl_numbers(nums), "target": str(target)},
            oracle_two_sum(nums, target),
        )
        for nums, target in deterministic
    ]
    for _ in range(RANDOM_CASES):
        size = rng.randint(3, 9)
        nums = rng.sample(range(-20, 21), size)
        first, second = rng.sample(range(size), 2)
        target = nums[first] + nums[second]
        cases.append(
            Case(
                {"numbers": decl_numbers(nums), "target": str(target)},
                oracle_two_sum(nums, target),
            )
        )
    return cases


def maximum_subarray_cases(rng: random.Random) -> list[Case]:
    deterministic = [
        [1],
        [-1],
        [-2, -1, -3],
        [0, 0, 0],
        [1, 2, 3, 4],
        [-2, 1, -3, 4, -1, 2, 1, -5, 4],
        [5, -10, 5],
    ]
    cases = [
        Case({"numbers": decl_numbers(nums)}, oracle_maximum_subarray(nums))
        for nums in deterministic
    ]
    for _ in range(RANDOM_CASES):
        nums = [rng.randint(-10, 10) for _ in range(rng.randint(1, 10))]
        cases.append(
            Case({"numbers": decl_numbers(nums)}, oracle_maximum_subarray(nums))
        )
    return cases


def remove_element_cases(rng: random.Random) -> list[Case]:
    deterministic = [
        ([3, 2, 2, 3], 3),
        ([1], 1),
        ([1], 2),
        ([0, 0, 0], 0),
        ([5, 4, 3, 2, 1], 3),
        ([], 0),
        ([-1, 0, -1, 2], -1),
    ]
    cases = [
        Case(
            {"numbers": decl_numbers(nums), "value": str(value)},
            oracle_remove_element(nums, value),
        )
        for nums, value in deterministic
    ]
    for _ in range(RANDOM_CASES):
        nums = [rng.randint(-5, 5) for _ in range(rng.randint(0, 9))]
        value = rng.randint(-5, 5)
        cases.append(
            Case(
                {"numbers": decl_numbers(nums), "value": str(value)},
                oracle_remove_element(nums, value),
            )
        )
    return cases


def remove_duplicates_cases(rng: random.Random) -> list[Case]:
    deterministic = [
        [1],
        [1, 1],
        [1, 2, 3],
        [0, 0, 1, 1, 1, 2, 2, 3, 3, 4],
        [-3, -3, -2, -1, -1],
        [5, 5, 5, 5],
        [1, 2, 2, 3],
    ]
    cases = [
        Case({"numbers": decl_numbers(nums)}, oracle_remove_duplicates(nums))
        for nums in deterministic
    ]
    for _ in range(RANDOM_CASES):
        nums = sorted(rng.choices(range(-4, 7), k=rng.randint(1, 9)))
        cases.append(
            Case({"numbers": decl_numbers(nums)}, oracle_remove_duplicates(nums))
        )
    return cases


def best_time_stock_cases(rng: random.Random) -> list[Case]:
    deterministic = [
        [7, 1, 5, 3, 6, 4],
        [7, 6, 4, 3, 1],
        [1],
        [2, 2, 2],
        [1, 2],
        [2, 1],
        [3, 3, 5, 0, 0, 3, 1, 4],
    ]
    cases = [
        Case({"prices": decl_numbers(prices)}, oracle_best_time(prices))
        for prices in deterministic
    ]
    for _ in range(RANDOM_CASES):
        prices = [rng.randint(0, 20) for _ in range(rng.randint(1, 10))]
        cases.append(
            Case({"prices": decl_numbers(prices)}, oracle_best_time(prices))
        )
    return cases


def move_zeroes_cases(rng: random.Random) -> list[Case]:
    deterministic = [
        [0, 1, 0, 3, 12],
        [0],
        [1],
        [0, 0, 0],
        [1, 2, 3],
        [4, 0, 5, 0, 6],
        [0, 0, 1],
    ]
    cases = [
        Case({"numbers": decl_numbers(nums)}, oracle_move_zeroes(nums))
        for nums in deterministic
    ]
    for _ in range(RANDOM_CASES):
        nums = [rng.randint(0, 5) for _ in range(rng.randint(0, 9))]
        cases.append(
            Case({"numbers": decl_numbers(nums)}, oracle_move_zeroes(nums))
        )
    return cases


def container_water_cases(rng: random.Random) -> list[Case]:
    deterministic = [
        [1, 8, 6, 2, 5, 4, 8, 3, 7],
        [1, 1],
        [4, 3, 2, 1],
        [0, 5],
        [2, 3, 4, 5, 18, 17, 6],
        [1, 2, 1],
        [5, 5, 5, 5],
    ]
    cases = [
        Case({"heights": decl_numbers(heights)}, oracle_container_water(heights))
        for heights in deterministic
    ]
    for _ in range(RANDOM_CASES):
        heights = [rng.randint(0, 15) for _ in range(rng.randint(2, 8))]
        cases.append(
            Case(
                {"heights": decl_numbers(heights)},
                oracle_container_water(heights),
            )
        )
    return cases


def pivot_cases(rng: random.Random) -> list[Case]:
    deterministic = [
        [1, 7, 3, 6, 5, 6],
        [1, 2, 3],
        [2, 1, -1],
        [1],
        [0, 0, 0],
        [2, -1, 1],
        [-1, -1, -1, -1],
    ]
    cases = [
        Case({"numbers": decl_numbers(nums)}, oracle_pivot(nums))
        for nums in deterministic
    ]
    for _ in range(RANDOM_CASES):
        nums = [rng.randint(-5, 5) for _ in range(rng.randint(1, 8))]
        cases.append(Case({"numbers": decl_numbers(nums)}, oracle_pivot(nums)))
    return cases


def plus_one_cases(rng: random.Random) -> list[Case]:
    deterministic = [
        [1, 2, 3],
        [9],
        [9, 9],
        [0],
        [1, 9, 9],
        [4, 3, 2, 1],
        [9, 8, 9],
    ]
    cases = [
        Case({"digits": decl_numbers(digits)}, oracle_plus_one(digits))
        for digits in deterministic
    ]
    for _ in range(RANDOM_CASES):
        length = rng.randint(1, 6)
        digits = [rng.randint(1, 9) if length > 1 else rng.randint(0, 9)]
        digits.extend(rng.randint(0, 9) for _ in range(length - 1))
        cases.append(
            Case({"digits": decl_numbers(digits)}, oracle_plus_one(digits))
        )
    return cases


def majority_cases(rng: random.Random) -> list[Case]:
    deterministic = [
        [3, 2, 3],
        [2, 2, 1, 1, 1, 2, 2],
        [1],
        [1, 1, 2],
        [4, 4, 4, 5, 5],
        [-1, -1, 2],
        [0, 0, 0],
    ]
    cases = [
        Case({"numbers": decl_numbers(nums)}, oracle_majority(nums))
        for nums in deterministic
    ]
    for _ in range(RANDOM_CASES):
        size = rng.randrange(3, 10, 2)
        majority = rng.randint(10, 20)
        nums = [majority] * (size // 2 + 1)
        while len(nums) < size:
            value = rng.randint(10, 20)
            if value != majority:
                nums.append(value)
        rng.shuffle(nums)
        cases.append(Case({"numbers": decl_numbers(nums)}, oracle_majority(nums)))
    return cases


def valid_palindrome_cases(rng: random.Random) -> list[Case]:
    deterministic = ["a", "aa", "ab", "racecar", "abcba", "abca", ""]
    cases = [
        Case({"word": eng_string(word)}, oracle_palindrome_text(word))
        for word in deterministic
    ]
    for _ in range(RANDOM_CASES):
        word = "".join(rng.choice("abcdefghijklmnopqrstuvwxyz") for _ in range(rng.randint(1, 9)))
        cases.append(
            Case({"word": eng_string(word)}, oracle_palindrome_text(word))
        )
    return cases


def reverse_string_cases(rng: random.Random) -> list[Case]:
    deterministic = ["", "a", "ab", "abc", "hello", "abba", "xyz"]
    cases = [
        Case({"word": eng_string(word)}, oracle_reverse_text(word))
        for word in deterministic
    ]
    for _ in range(RANDOM_CASES):
        word = "".join(rng.choice("abcdefghijklmnopqrstuvwxyz") for _ in range(rng.randint(1, 10)))
        cases.append(
            Case({"word": eng_string(word)}, oracle_reverse_text(word))
        )
    return cases


def subsequence_cases(rng: random.Random) -> list[Case]:
    deterministic = [
        ("abc", "ahbgdc"),
        ("axc", "ahbgdc"),
        ("", "abc"),
        ("abc", ""),
        ("", ""),
        ("a", "a"),
        ("aaa", "aaaa"),
    ]
    cases = [
        Case(
            {"source": eng_string(source), "target": eng_string(target)},
            oracle_subsequence(source, target),
        )
        for source, target in deterministic
    ]
    for _ in range(RANDOM_CASES):
        source = "".join(rng.choice("uvwxyz") for _ in range(rng.randint(2, 5)))
        target = "".join(rng.choice("uvwxyz") for _ in range(rng.randint(3, 10)))
        cases.append(
            Case(
                {"source": eng_string(source), "target": eng_string(target)},
                oracle_subsequence(source, target),
            )
        )
    return cases


def squares_sorted_cases(rng: random.Random) -> list[Case]:
    deterministic = [
        [1],
        [-4, -1, 0, 3, 10],
        [-3, -2, -1],
        [0, 0, 1],
        [1, 2, 3],
        [-5, 5],
        [-2, 0, 2],
    ]
    cases = [
        Case(
            {"numbers": decl_numbers(nums), "size": str(len(nums))},
            oracle_squares(nums),
        )
        for nums in deterministic
    ]
    for _ in range(RANDOM_CASES):
        nums = sorted(rng.choices(range(-10, 11), k=rng.randint(1, 8)))
        cases.append(
            Case(
                {"numbers": decl_numbers(nums), "size": str(len(nums))},
                oracle_squares(nums),
            )
        )
    return cases


def binary_search_cases(rng: random.Random) -> list[Case]:
    deterministic = [
        ([1], 1),
        ([1], 0),
        ([-1, 0, 3, 5, 9, 12], 9),
        ([-1, 0, 3, 5, 9, 12], 2),
        ([1, 3, 5, 7], 1),
        ([1, 3, 5, 7], 7),
        ([2, 4, 6], 5),
    ]
    cases = [
        Case(
            {"numbers": decl_numbers(nums), "target": str(target)},
            oracle_binary_search(nums, target),
        )
        for nums, target in deterministic
    ]
    for _ in range(RANDOM_CASES):
        nums = sorted(rng.sample(range(-10, 21), rng.randint(1, 9)))
        target = rng.randint(-12, 22)
        cases.append(
            Case(
                {"numbers": decl_numbers(nums), "target": str(target)},
                oracle_binary_search(nums, target),
            )
        )
    return cases


def search_insert_cases(rng: random.Random) -> list[Case]:
    deterministic = [
        ([1, 3, 5, 6], 5),
        ([1, 3, 5, 6], 2),
        ([1, 3, 5, 6], 7),
        ([1], 0),
        ([1], 1),
        ([1, 3], 2),
        ([-5, -1, 0, 2], -3),
    ]
    cases = [
        Case(
            {"numbers": decl_numbers(nums), "target": str(target)},
            oracle_search_insert(nums, target),
        )
        for nums, target in deterministic
    ]
    for _ in range(RANDOM_CASES):
        nums = sorted(rng.sample(range(-10, 16), rng.randint(1, 8)))
        target = rng.randint(-12, 18)
        cases.append(
            Case(
                {"numbers": decl_numbers(nums), "target": str(target)},
                oracle_search_insert(nums, target),
            )
        )
    return cases


def sqrt_cases(rng: random.Random) -> list[Case]:
    deterministic = [0, 1, 2, 4, 15, 16, 99]
    cases = [
        Case({"value": str(value)}, oracle_sqrt(value))
        for value in deterministic
    ]
    for value in sample_excluding(rng, 100, 10_000, RANDOM_CASES, set(deterministic)):
        cases.append(Case({"value": str(value)}, oracle_sqrt(value)))
    return cases


def climbing_stairs_cases(rng: random.Random) -> list[Case]:
    deterministic = [1, 2, 3, 5, 10, 15, 20]
    cases = [
        Case({"target": str(value)}, oracle_climbing_stairs(value))
        for value in deterministic
    ]
    pool = [value for value in range(4, 21) if value not in deterministic]
    for value in rng.sample(pool, RANDOM_CASES):
        cases.append(Case({"target": str(value)}, oracle_climbing_stairs(value)))
    return cases


def fibonacci_cases(rng: random.Random) -> list[Case]:
    deterministic = [0, 1, 2, 3, 4, 10, 20]
    cases = [
        Case({"count": str(value)}, oracle_fibonacci(value))
        for value in deterministic
    ]
    pool = [value for value in range(5, 26) if value not in deterministic]
    for value in rng.sample(pool, RANDOM_CASES):
        cases.append(Case({"count": str(value)}, oracle_fibonacci(value)))
    return cases


def house_robber_cases(rng: random.Random) -> list[Case]:
    deterministic = [
        [1, 2, 3, 1],
        [2, 7, 9, 3, 1],
        [0],
        [5],
        [2, 1, 1, 2],
        [0, 0, 0],
        [10, 1, 1, 10],
    ]
    cases = [
        Case({"houses": decl_numbers(houses)}, oracle_house_robber(houses))
        for houses in deterministic
    ]
    for _ in range(RANDOM_CASES):
        houses = [rng.randint(0, 20) for _ in range(rng.randint(1, 10))]
        cases.append(
            Case({"houses": decl_numbers(houses)}, oracle_house_robber(houses))
        )
    return cases


def coin_change_cases(rng: random.Random) -> list[Case]:
    deterministic = [
        ([1, 2, 5], 11),
        ([2], 3),
        ([1], 0),
        ([5], 5),
        ([3, 7], 10),
        ([2, 5], 11),
        ([1, 2, 5], 0),
    ]
    cases = [
        Case(
            {"coins": decl_numbers(coins), "amount": str(amount)},
            oracle_coin_change(coins, amount),
        )
        for coins, amount in deterministic
    ]
    for _ in range(RANDOM_CASES):
        coins = sorted(rng.sample(range(1, 7), rng.randint(1, 3)))
        amount = rng.randint(0, 25)
        cases.append(
            Case(
                {"coins": decl_numbers(coins), "amount": str(amount)},
                oracle_coin_change(coins, amount),
            )
        )
    return cases


def edit_distance_cases(rng: random.Random) -> list[Case]:
    deterministic = [
        ("horse", "ros"),
        ("intention", "execution"),
        ("", ""),
        ("a", ""),
        ("", "a"),
        ("abc", "abc"),
        ("kitten", "sitting"),
    ]
    cases = [
        Case(
            {"first": eng_string(first), "second": eng_string(second)},
            oracle_edit_distance(first, second),
        )
        for first, second in deterministic
    ]
    for _ in range(RANDOM_CASES):
        first = "".join(rng.choice("abcd") for _ in range(rng.randint(0, 6)))
        second = "".join(rng.choice("abcd") for _ in range(rng.randint(0, 6)))
        cases.append(
            Case(
                {"first": eng_string(first), "second": eng_string(second)},
                oracle_edit_distance(first, second),
            )
        )
    return cases


def lcs_cases(rng: random.Random) -> list[Case]:
    deterministic = [
        ("abcde", "ace"),
        ("abc", "abc"),
        ("abc", "def"),
        ("", "abc"),
        ("a", "a"),
        ("aggtab", "gxtxayb"),
        ("ab", "ba"),
    ]
    cases = [
        Case(
            {"first": eng_string(first), "second": eng_string(second)},
            oracle_lcs(first, second),
        )
        for first, second in deterministic
    ]
    for _ in range(RANDOM_CASES):
        first = "".join(rng.choice("abcde") for _ in range(rng.randint(0, 7)))
        second = "".join(rng.choice("abcde") for _ in range(rng.randint(0, 7)))
        cases.append(
            Case(
                {"first": eng_string(first), "second": eng_string(second)},
                oracle_lcs(first, second),
            )
        )
    return cases


def partition_subset_cases(rng: random.Random) -> list[Case]:
    deterministic = [
        [1, 5, 11, 5],
        [1, 2, 3, 5],
        [2, 2],
        [1],
        [1, 1],
        [3, 3, 3, 4, 5],
        [2, 2, 2, 2],
    ]
    cases = [
        Case({"numbers": decl_numbers(nums)}, oracle_partition_subset(nums))
        for nums in deterministic
    ]
    for _ in range(RANDOM_CASES):
        nums = [rng.randint(1, 10) for _ in range(rng.randint(1, 8))]
        cases.append(
            Case({"numbers": decl_numbers(nums)}, oracle_partition_subset(nums))
        )
    return cases


def min_cost_stairs_cases(rng: random.Random) -> list[Case]:
    deterministic = [
        [10, 15, 20],
        [1, 100, 1, 1, 1, 100, 1, 1, 100, 1],
        [5, 5],
        [0, 0],
        [1, 2],
        [10, 1],
        [0, 1, 2],
    ]
    cases = [
        Case({"costs": decl_numbers(costs)}, oracle_min_cost_stairs(costs))
        for costs in deterministic
    ]
    for _ in range(RANDOM_CASES):
        costs = [rng.randint(0, 20) for _ in range(rng.randint(2, 8))]
        cases.append(
            Case({"costs": decl_numbers(costs)}, oracle_min_cost_stairs(costs))
        )
    return cases


def unique_paths_cases(rng: random.Random) -> list[Case]:
    deterministic = [(1, 1), (1, 5), (5, 1), (3, 3), (3, 7), (2, 2), (4, 5)]
    cases = [
        Case(
            {"rows": str(rows), "cols": str(cols)},
            oracle_unique_paths(rows, cols),
        )
        for rows, cols in deterministic
    ]
    pool = [
        (rows, cols)
        for rows in range(1, 13)
        for cols in range(1, 13)
        if (rows, cols) not in set(deterministic)
    ]
    for rows, cols in rng.sample(pool, RANDOM_CASES):
        cases.append(
            Case(
                {"rows": str(rows), "cols": str(cols)},
                oracle_unique_paths(rows, cols),
            )
        )
    return cases


def min_path_sum_cases(rng: random.Random) -> list[Case]:
    deterministic = [
        (1, 1, [5]),
        (3, 3, [1, 3, 1, 1, 5, 1, 4, 2, 1]),
        (2, 2, [1, 2, 3, 4]),
        (1, 4, [1, 2, 3, 4]),
        (4, 1, [1, 2, 3, 4]),
        (2, 3, [0, 0, 0, 0, 0, 0]),
        (3, 2, [5, 9, 2, 1, 8, 3]),
    ]
    cases = [
        Case(
            {"grid": decl_numbers(grid), "columns": str(cols)},
            oracle_min_path_sum(rows, cols, grid),
        )
        for rows, cols, grid in deterministic
    ]
    for _ in range(RANDOM_CASES):
        rows, cols = rng.randint(1, 5), rng.randint(1, 5)
        grid = [rng.randint(0, 9) for _ in range(rows * cols)]
        cases.append(
            Case(
                {"grid": decl_numbers(grid), "columns": str(cols)},
                oracle_min_path_sum(rows, cols, grid),
            )
        )
    return cases


def rotting_oranges_cases(rng: random.Random) -> list[Case]:
    deterministic = [
        [0, 0, 0, 0, 0, 0, 0, 0, 0],
        [2, 2, 2, 2, 2, 2, 2, 2, 2],
        [2, 1, 1, 1, 1, 0, 0, 1, 1],
        [2, 0, 0, 0, 0, 0, 0, 0, 0],
        [0, 1, 0, 0, 0, 0, 0, 0, 0],
        [1, 1, 1, 1, 2, 1, 1, 1, 1],
        [2, 1, 1, 0, 1, 0, 0, 1, 2],
    ]
    cases = [
        Case({"gridvalues": eng_numbers(grid)}, oracle_rotting_oranges(grid.copy()))
        for grid in deterministic
    ]
    for _ in range(RANDOM_CASES):
        grid = [rng.choice((0, 1, 2)) for _ in range(9)]
        cases.append(
            Case(
                {"gridvalues": eng_numbers(grid)},
                oracle_rotting_oranges(grid.copy()),
            )
        )
    return cases


def valid_anagram_cases(rng: random.Random) -> list[Case]:
    deterministic = [
        ("anagram", "nagaram"),
        ("rat", "car"),
        ("a", "a"),
        ("ab", "ba"),
        ("", ""),
        ("a", "aa"),
        ("abc", "cba"),
    ]
    cases = [
        Case(
            {"first": eng_string(first), "second": eng_string(second)},
            oracle_valid_anagram(first, second),
        )
        for first, second in deterministic
    ]
    for _ in range(RANDOM_CASES):
        first = "".join(rng.choice("abc") for _ in range(rng.randint(0, 7)))
        second = "".join(rng.choice("abc") for _ in range(rng.randint(0, 7)))
        cases.append(
            Case(
                {"first": eng_string(first), "second": eng_string(second)},
                oracle_valid_anagram(first, second),
            )
        )
    return cases


def longest_common_prefix_cases(rng: random.Random) -> list[Case]:
    deterministic = [
        ["flower", "flow", "flight"],
        ["dog", "racecar", "car"],
        ["a"],
        ["same", "same"],
        ["abc", "abc", "abc"],
        ["prefix", "pre", "prelude"],
        ["x", "y"],
    ]
    cases = [
        Case({"words": decl_words(words)}, oracle_longest_common_prefix(words))
        for words in deterministic
    ]
    for _ in range(RANDOM_CASES):
        words = [
            "".join(rng.choice("abcdef") for _ in range(rng.randint(1, 6)))
            for _ in range(rng.randint(1, 4))
        ]
        cases.append(
            Case(
                {"words": decl_words(words)},
                oracle_longest_common_prefix(words),
            )
        )
    return cases


def length_last_word_cases(rng: random.Random) -> list[Case]:
    deterministic = [
        "Hello World",
        "   fly me   to   the moon  ",
        "a",
        "a ",
        " a",
        "abc def",
        "  multiple   spaces  ",
    ]
    cases = [
        Case({"word": eng_string(text)}, oracle_length_last_word(text))
        for text in deterministic
    ]
    for _ in range(RANDOM_CASES):
        words = [
            "".join(rng.choice("abcdef") for _ in range(rng.randint(1, 5)))
            for _ in range(rng.randint(1, 4))
        ]
        leading = " " * rng.randint(0, 2)
        trailing = " " * rng.randint(0, 2)
        text = leading + (" " * rng.randint(1, 3)).join(words) + trailing
        cases.append(
            Case({"word": eng_string(text)}, oracle_length_last_word(text))
        )
    return cases


def add_binary_cases(rng: random.Random) -> list[Case]:
    deterministic = [
        ("11", "1"),
        ("0", "0"),
        ("1", "0"),
        ("1010", "1011"),
        ("111", "111"),
        ("0", "1"),
        ("100", "110010"),
    ]
    cases = [
        Case(
            {"source": eng_string(first), "target": eng_string(second)},
            oracle_add_binary(first, second),
        )
        for first, second in deterministic
    ]
    for _ in range(RANDOM_CASES):
        first = bin(rng.randint(256, 5000))[2:]
        second = bin(rng.randint(256, 5000))[2:]
        cases.append(
            Case(
                {"source": eng_string(first), "target": eng_string(second)},
                oracle_add_binary(first, second),
            )
        )
    return cases


def fizz_buzz_cases(rng: random.Random) -> list[Case]:
    deterministic = [1, 3, 5, 15, 2, 7, 20]
    cases = [
        Case({"count": str(value)}, oracle_fizz_buzz(value))
        for value in deterministic
    ]
    pool = [value for value in range(4, 31) if value not in deterministic]
    for value in rng.sample(pool, RANDOM_CASES):
        cases.append(Case({"count": str(value)}, oracle_fizz_buzz(value)))
    return cases


def palindrome_number_cases(rng: random.Random) -> list[Case]:
    deterministic = [121, -121, 10, 0, 1, 12321, 123]
    cases = [
        Case({"value": str(value)}, oracle_palindrome_number(value))
        for value in deterministic
    ]
    for value in sample_excluding(
        rng, -10_000, 10_000, RANDOM_CASES, set(deterministic)
    ):
        cases.append(Case({"value": str(value)}, oracle_palindrome_number(value)))
    return cases


def reverse_integer_cases(rng: random.Random) -> list[Case]:
    deterministic = [123, -123, 120, 0, 7, -7, 10]
    cases = [
        Case({"value": str(value)}, oracle_reverse_integer(value))
        for value in deterministic
    ]
    for value in sample_excluding(
        rng, -20_000, 20_000, RANDOM_CASES, set(deterministic)
    ):
        cases.append(Case({"value": str(value)}, oracle_reverse_integer(value)))
    return cases


def add_digits_cases(rng: random.Random) -> list[Case]:
    deterministic = [0, 38, 9, 10, 99, 12_345, 999]
    cases = [
        Case({"value": str(value)}, oracle_add_digits(value))
        for value in deterministic
    ]
    for value in sample_excluding(
        rng, 1, 100_000, RANDOM_CASES, set(deterministic)
    ):
        cases.append(Case({"value": str(value)}, oracle_add_digits(value)))
    return cases


def ugly_number_cases(rng: random.Random) -> list[Case]:
    deterministic = [1, 6, 8, 14, 7, 0, 30]
    cases = [
        Case({"value": str(value)}, oracle_ugly_number(value))
        for value in deterministic
    ]
    for value in sample_excluding(
        rng, 1, 1000, RANDOM_CASES, set(deterministic)
    ):
        cases.append(Case({"value": str(value)}, oracle_ugly_number(value)))
    return cases


def happy_number_cases(rng: random.Random) -> list[Case]:
    deterministic = [19, 2, 1, 7, 100, 20, 999]
    cases = [
        Case({"value": str(value)}, oracle_happy_number(value))
        for value in deterministic
    ]
    for value in sample_excluding(
        rng, 1, 1000, RANDOM_CASES, set(deterministic)
    ):
        cases.append(Case({"value": str(value)}, oracle_happy_number(value)))
    return cases


def power_of_two_cases(rng: random.Random) -> list[Case]:
    deterministic = [1, 2, 3, 4, 16, 15, 1024]
    cases = [
        Case({"value": str(value)}, oracle_power_of_two(value))
        for value in deterministic
    ]
    pool = [value for value in range(5, 5001) if value not in deterministic]
    for value in rng.sample(pool, RANDOM_CASES):
        cases.append(Case({"value": str(value)}, oracle_power_of_two(value)))
    return cases


def single_number_cases(rng: random.Random) -> list[Case]:
    deterministic = [
        [2, 2, 1],
        [4, 1, 2, 1, 2],
        [1],
        [-1, -1, -2],
        [0, 0, 7],
        [5, 3, 5],
        [100],
    ]
    cases = [
        Case({"numbers": decl_numbers(nums)}, oracle_single_number(nums))
        for nums in deterministic
    ]
    for _ in range(RANDOM_CASES):
        unique = rng.randint(-20, 20)
        nums = [unique]
        for value in rng.sample(range(-20, 21), rng.randint(1, 4)):
            if value != unique:
                nums.extend([value, value])
        rng.shuffle(nums)
        cases.append(
            Case({"numbers": decl_numbers(nums)}, oracle_single_number(nums))
        )
    return cases


def one_bits_cases(rng: random.Random) -> list[Case]:
    deterministic = [0, 1, 2, 3, 7, 8, 255]
    cases = [
        Case({"value": str(value)}, oracle_number_of_1_bits(value))
        for value in deterministic
    ]
    for value in sample_excluding(
        rng, 4, 10_000, RANDOM_CASES, set(deterministic)
    ):
        cases.append(Case({"value": str(value)}, oracle_number_of_1_bits(value)))
    return cases


def missing_number_cases(rng: random.Random) -> list[Case]:
    deterministic = [
        [3, 0, 1],
        [0, 1],
        [0],
        [],
        [9, 6, 4, 2, 3, 5, 7, 0, 1],
        [1],
        [2, 0, 1],
    ]
    cases = [
        Case({"numbers": decl_numbers(nums)}, oracle_missing_number(nums))
        for nums in deterministic
    ]
    for offset in range(RANDOM_CASES):
        size = 11 + offset
        missing = rng.randint(0, size)
        nums = [value for value in range(size + 1) if value != missing]
        rng.shuffle(nums)
        cases.append(
            Case({"numbers": decl_numbers(nums)}, oracle_missing_number(nums))
        )
    return cases


def counting_bits_cases(rng: random.Random) -> list[Case]:
    deterministic = [0, 1, 2, 5, 8, 16, 31]
    cases = [
        Case({"limit": str(value), "size": str(value + 1)}, oracle_counting_bits(value))
        for value in deterministic
    ]
    pool = [value for value in range(3, 41) if value not in deterministic]
    for value in rng.sample(pool, RANDOM_CASES):
        cases.append(
            Case(
                {"limit": str(value), "size": str(value + 1)},
                oracle_counting_bits(value),
            )
        )
    return cases


def valid_parentheses_cases(rng: random.Random) -> list[Case]:
    deterministic = ["()", "()[]{}", "(]", "([)]", "{[]}", "", "((()))"]
    cases = [
        Case({"word": decl_brackets(word)}, oracle_valid_parentheses(word))
        for word in deterministic
    ]
    for _ in range(RANDOM_CASES):
        word = "".join(rng.choice("()[]{}") for _ in range(rng.randint(1, 8)))
        cases.append(
            Case({"word": decl_brackets(word)}, oracle_valid_parentheses(word))
        )
    return cases


def selection_sort_cases(rng: random.Random) -> list[Case]:
    deterministic = [
        [3, 1, 2],
        [1],
        [5, 4, 3, 2, 1],
        [2, 2, 2],
        [-3, 0, -1, 2],
        [0],
        [9, 8, 7, 6, 5, 4, 3, 2, 1],
    ]
    cases = [
        Case(
            {
                "numbersload": " ".join(
                    f"Place {value} into numbers." for value in nums
                )
            },
            oracle_selection_sort(nums),
        )
        for nums in deterministic
    ]
    for _ in range(RANDOM_CASES):
        nums = [rng.randint(-10, 10) for _ in range(rng.randint(1, 8))]
        cases.append(
            Case(
                {
                    "numbersload": " ".join(
                        f"Place {value} into numbers." for value in nums
                    )
                },
                oracle_selection_sort(nums),
            )
        )
    return cases


def sort_by_parity_cases(rng: random.Random) -> list[Case]:
    deterministic = [
        [3, 1, 2, 4],
        [0],
        [1, 3, 5],
        [2, 4, 6],
        [],
        [1, 0, 2, 0, 3],
        [-2, -1, 0, 1],
    ]
    cases = [
        Case({"numbers": decl_numbers(nums)}, oracle_sort_by_parity(nums))
        for nums in deterministic
    ]
    for _ in range(RANDOM_CASES):
        nums = [rng.randint(-5, 5) for _ in range(rng.randint(1, 9))]
        cases.append(
            Case({"numbers": decl_numbers(nums)}, oracle_sort_by_parity(nums))
        )
    return cases


def reverse_list_cases(rng: random.Random) -> list[Case]:
    deterministic = [
        [1, 2, 3, 4, 5],
        [1],
        [],
        [1, 2],
        [5, 4, 3, 2, 1],
        [0, 0],
        [-1, 2, -3],
    ]
    cases = [
        Case({"nodes": decl_numbers(nums)}, oracle_reverse_list(nums))
        for nums in deterministic
    ]
    for _ in range(RANDOM_CASES):
        nums = [rng.randint(-10, 10) for _ in range(rng.randint(0, 8))]
        cases.append(
            Case({"nodes": decl_numbers(nums)}, oracle_reverse_list(nums))
        )
    return cases


def merge_lists_cases(rng: random.Random) -> list[Case]:
    deterministic = [
        ([1, 2, 4], [1, 3, 4]),
        ([], [1]),
        ([1], []),
        ([1, 3, 5], [2, 4, 6]),
        ([1], [1]),
        ([2, 2], [2, 2]),
        ([], []),
    ]
    cases = [
        Case(
            {"first": decl_numbers(first), "second": decl_numbers(second)},
            oracle_merge_lists(first, second),
        )
        for first, second in deterministic
    ]
    for _ in range(RANDOM_CASES):
        first = sorted(rng.choices(range(20, 31), k=rng.randint(0, 5)))
        second = sorted(rng.choices(range(20, 31), k=rng.randint(0, 5)))
        if not first and not second:
            first = [rng.randint(20, 30)]
        cases.append(
            Case(
                {"first": decl_numbers(first), "second": decl_numbers(second)},
                oracle_merge_lists(first, second),
            )
        )
    return cases


def center_star_cases(rng: random.Random) -> list[Case]:
    deterministic = [
        (3, [(1, 0), (2, 0)]),
        (4, [(0, 1), (2, 1), (3, 1)]),
        (3, [(0, 1), (0, 2)]),
        (5, [(4, 0), (4, 1), (4, 2), (4, 3)]),
        (4, [(0, 2), (3, 2), (1, 2)]),
        (3, [(2, 0), (2, 1)]),
        (6, [(5, 0), (5, 1), (5, 2), (5, 3), (5, 4)]),
    ]
    cases = []
    for size, edges in deterministic:
        flat = [value for edge in edges for value in edge]
        cases.append(
            Case(
                {"size": str(size), "edges": decl_numbers(flat)},
                oracle_center_star(size, flat),
            )
        )
    for _ in range(RANDOM_CASES):
        size = rng.randint(8, 12)
        center = rng.randint(0, size - 1)
        others = [value for value in range(size) if value != center]
        edges = [(center, value) for value in others]
        rng.shuffle(edges)
        flat = [value for edge in edges for value in edge]
        cases.append(
            Case(
                {"size": str(size), "edges": decl_numbers(flat)},
                oracle_center_star(size, flat),
            )
        )
    return cases


def path_exists_cases(rng: random.Random) -> list[Case]:
    deterministic = [
        (3, [], 0, 2),
        (3, [(0, 1), (1, 2)], 0, 2),
        (4, [(0, 1), (2, 3)], 0, 3),
        (5, [(0, 1), (1, 2), (2, 3), (3, 4)], 0, 4),
        (2, [(0, 1)], 1, 0),
        (4, [(0, 2), (2, 3)], 0, 3),
        (6, [(0, 1), (2, 3), (4, 5)], 1, 5),
    ]
    cases = []
    for size, edges, source, destination in deterministic:
        flat = [value for edge in edges for value in edge]
        cases.append(
            Case(
                {
                    "size": str(size),
                    "edges": decl_numbers(flat),
                    "source": str(source),
                    "destination": str(destination),
                },
                oracle_path_exists(size, flat, source, destination),
            )
        )
    for _ in range(RANDOM_CASES):
        size = rng.randint(7, 10)
        possible = [
            (first, second)
            for first in range(size)
            for second in range(first + 1, size)
        ]
        count = rng.randint(0, min(5, len(possible)))
        edges = rng.sample(possible, count)
        source = rng.randint(0, size - 1)
        destination = rng.randint(0, size - 1)
        flat = [value for edge in edges for value in edge]
        cases.append(
            Case(
                {
                    "size": str(size),
                    "edges": decl_numbers(flat),
                    "source": str(source),
                    "destination": str(destination),
                },
                oracle_path_exists(size, flat, source, destination),
            )
        )
    return cases


ALGORITHMS = [
    Algorithm("two_sum", "Arrays", "two_sum.eng", two_sum_cases),
    Algorithm(
        "maximum_subarray", "Arrays", "maximum_subarray.eng", maximum_subarray_cases
    ),
    Algorithm("remove_element", "Arrays", "remove_element.eng", remove_element_cases),
    Algorithm(
        "remove_duplicates", "Arrays", "remove_duplicates.eng", remove_duplicates_cases
    ),
    Algorithm("best_time_stock", "Arrays", "best_time_stock.eng", best_time_stock_cases),
    Algorithm("move_zeroes", "Arrays", "move_zeroes.eng", move_zeroes_cases),
    Algorithm("container_water", "Two Pointers", "container_water.eng", container_water_cases),
    Algorithm("find_pivot_index", "Arrays", "find_pivot_index.eng", pivot_cases),
    Algorithm("plus_one", "Arrays", "plus_one.eng", plus_one_cases),
    Algorithm("majority_element", "Arrays", "majority_element.eng", majority_cases),
    Algorithm(
        "valid_palindrome", "Two Pointers", "valid_palindrome.eng", valid_palindrome_cases
    ),
    Algorithm("reverse_string", "Two Pointers", "reverse_string.eng", reverse_string_cases),
    Algorithm(
        "is_subsequence", "Two Pointers", "is_subsequence.eng", subsequence_cases
    ),
    Algorithm("squares_sorted", "Two Pointers", "squares_sorted.eng", squares_sorted_cases),
    Algorithm("binary_search", "Binary Search", "binary_search.eng", binary_search_cases),
    Algorithm("search_insert", "Binary Search", "search_insert.eng", search_insert_cases),
    Algorithm("sqrt_integer", "Binary Search", "sqrt_integer.eng", sqrt_cases),
    Algorithm(
        "climbing_stairs", "Dynamic Programming", "climbing_stairs.eng", climbing_stairs_cases
    ),
    Algorithm("fibonacci", "Dynamic Programming", "fibonacci.eng", fibonacci_cases),
    Algorithm("house_robber", "Dynamic Programming", "house_robber.eng", house_robber_cases),
    Algorithm("coin_change", "Dynamic Programming", "coin_change.eng", coin_change_cases),
    Algorithm("edit_distance", "Dynamic Programming", "edit_distance.eng", edit_distance_cases),
    Algorithm(
        "longest_common_subsequence",
        "Dynamic Programming",
        "longest_common_subsequence.eng",
        lcs_cases,
    ),
    Algorithm(
        "partition_equal_subset",
        "Dynamic Programming",
        "partition_equal_subset.eng",
        partition_subset_cases,
    ),
    Algorithm(
        "min_cost_climbing_stairs",
        "Dynamic Programming",
        "min_cost_climbing_stairs.eng",
        min_cost_stairs_cases,
    ),
    Algorithm("unique_paths", "Grids", "unique_paths.eng", unique_paths_cases),
    Algorithm("minimum_path_sum", "Grids", "minimum_path_sum.eng", min_path_sum_cases),
    Algorithm("rotting_oranges", "Grids", "rotting_oranges.eng", rotting_oranges_cases),
    Algorithm("valid_anagram", "Strings", "valid_anagram.eng", valid_anagram_cases),
    Algorithm(
        "longest_common_prefix", "Strings", "longest_common_prefix.eng", longest_common_prefix_cases
    ),
    Algorithm("length_last_word", "Strings", "length_last_word.eng", length_last_word_cases),
    Algorithm("add_binary", "Strings", "add_binary.eng", add_binary_cases),
    Algorithm("fizz_buzz", "Math", "fizz_buzz.eng", fizz_buzz_cases),
    Algorithm("palindrome_number", "Math", "palindrome_number.eng", palindrome_number_cases),
    Algorithm("reverse_integer", "Math", "reverse_integer.eng", reverse_integer_cases),
    Algorithm("add_digits", "Math", "add_digits.eng", add_digits_cases),
    Algorithm("ugly_number", "Math", "ugly_number.eng", ugly_number_cases),
    Algorithm("happy_number", "Math", "happy_number.eng", happy_number_cases),
    Algorithm("power_of_two", "Bitwise", "power_of_two.eng", power_of_two_cases),
    Algorithm("single_number", "Bitwise", "single_number.eng", single_number_cases),
    Algorithm(
        "number_of_1_bits", "Bitwise", "number_of_1_bits.eng", one_bits_cases
    ),
    Algorithm("missing_number", "Bitwise", "missing_number.eng", missing_number_cases),
    Algorithm("counting_bits", "Bitwise", "counting_bits.eng", counting_bits_cases),
    Algorithm(
        "valid_parentheses", "Stacks", "valid_parentheses.eng", valid_parentheses_cases
    ),
    Algorithm("selection_sort", "Sorting", "selection_sort.eng", selection_sort_cases),
    Algorithm("sort_by_parity", "Sorting", "sort_by_parity.eng", sort_by_parity_cases),
    Algorithm("reverse_linked_list", "Lists", "reverse_linked_list.eng", reverse_list_cases),
    Algorithm(
        "merge_two_sorted_lists", "Lists", "merge_two_sorted_lists.eng", merge_lists_cases
    ),
    Algorithm(
        "find_center_star_graph", "Graphs", "find_center_star_graph.eng", center_star_cases
    ),
    Algorithm(
        "find_if_path_exists", "Graphs", "find_if_path_exists.eng", path_exists_cases
    ),
]


def render(template: str, inputs: dict[str, str]) -> str:
    def replace(match: re.Match[str]) -> str:
        key = match.group(1)
        if key not in inputs:
            raise KeyError(f"template placeholder {key!r} has no value")
        return inputs[key]

    rendered = re.sub(r"\{\{([a-z_]+)\}\}", replace, template)
    if re.search(r"\{\{[a-z_]+\}\}", rendered):
        raise ValueError("template contains an unresolved placeholder")
    return rendered


def load_template(name: str) -> str:
    return (TEMPLATE_DIR / name).read_text(encoding="utf-8")


def build_all_cases() -> list[tuple[Algorithm, list[Case]]]:
    rng = random.Random(SEED)
    built: list[tuple[Algorithm, list[Case]]] = []
    for algorithm in ALGORITHMS:
        cases = algorithm.build(rng)
        if len(cases) != EDGE_CASES + RANDOM_CASES:
            raise ValueError(
                f"{algorithm.name}: expected {EDGE_CASES + RANDOM_CASES} cases, "
                f"got {len(cases)}"
            )
        keys = [tuple(sorted(case.inputs.items())) for case in cases]
        if len(set(keys)) != len(keys):
            raise ValueError(f"{algorithm.name}: duplicate case inputs")
        built.append((algorithm, cases))
    return built


def run_one(
    tc: Path, mode: str, source: Path
) -> tuple[int, bytes, bytes]:
    process = subprocess.run(
        [str(tc), mode, str(source)],
        cwd=ROOT,
        stdin=subprocess.DEVNULL,
        stdout=subprocess.PIPE,
        stderr=subprocess.PIPE,
        timeout=180,
    )
    return process.returncode, process.stdout, process.stderr


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument(
        "--tc",
        type=Path,
        default=DEFAULT_TC,
        help="path to the release tc binary (default: target/release/tc)",
    )
    parser.add_argument(
        "--algorithm",
        action="append",
        default=[],
        help="only run the named algorithm(s); may be repeated",
    )
    parser.add_argument(
        "--list", action="store_true", help="list algorithms and exit"
    )
    parser.add_argument(
        "--jobs",
        type=int,
        default=min(8, max(1, os.cpu_count() or 1)),
        help="parallel compiler invocations (default: min(8, available CPUs))",
    )
    parser.add_argument(
        "--keep", action="store_true", help="keep generated .eng programs"
    )
    args = parser.parse_args()

    if args.list:
        for algorithm in ALGORITHMS:
            print(f"{algorithm.name:28} {algorithm.category}")
        print(f"total: {len(ALGORITHMS)} algorithms")
        return 0

    selected = ALGORITHMS
    if args.algorithm:
        wanted = set(args.algorithm)
        selected = [algorithm for algorithm in ALGORITHMS if algorithm.name in wanted]
        missing = wanted - {algorithm.name for algorithm in selected}
        if missing:
            print(
                "differential: unknown algorithm(s): " + ", ".join(sorted(missing)),
                file=sys.stderr,
            )
            return 1

    if not args.tc.exists():
        print(
            f"differential: {args.tc} is missing; run `make release` first",
            file=sys.stderr,
        )
        return 1

    # Build cases in ALGORITHMS order so the seeded stream is stable even when
    # a subset is selected on the command line.
    built = build_all_cases()
    built = [
        (algorithm, cases)
        for algorithm, cases in built
        if algorithm in selected
    ]

    temp_root = Path(tempfile.mkdtemp(prefix="tc-diff-"))
    work: list[tuple[Algorithm, int, Case, Path]] = []
    prose_failures: list[str] = []
    for algorithm, cases in built:
        template = load_template(algorithm.template)
        for index, case in enumerate(cases, 1):
            source = temp_root / f"{algorithm.name}-{index:02d}.eng"
            rendered = render(template, case.inputs)
            source.write_text(rendered, encoding="utf-8")
            prose_failures.extend(check_pure_english(source, rendered))
            work.append((algorithm, index, case, source))

    if prose_failures:
        print(
            f"differential oracle: {len(prose_failures)} writer-prose gate "
            "violation(s)",
            file=sys.stderr,
        )
        for violation in prose_failures[:20]:
            print(f"  {violation}", file=sys.stderr)
        print(f"generated programs: {temp_root}", file=sys.stderr)
        return 1

    failures: list[str] = []
    results: dict[str, list[bool]] = {algorithm.name: [] for algorithm, _ in built}

    def task(entry: tuple[Algorithm, int, Case, Path, str]) -> tuple[str, int, str, Case, Path, int, bytes, bytes]:
        algorithm, index, case, source, mode = entry
        code, stdout, stderr = run_one(args.tc, mode, source)
        return algorithm.name, index, mode, case, source, code, stdout, stderr

    tasks = [
        (algorithm, index, case, source, mode)
        for algorithm, index, case, source in work
        for mode in ("interp", "run")
    ]

    with ThreadPoolExecutor(max_workers=max(1, args.jobs)) as pool:
        for name, index, mode, case, source, code, stdout, stderr in pool.map(
            task, tasks
        ):
            expected = case.expected.encode()
            ok = code == 0 and stdout == expected
            results[name].append(ok)
            if not ok:
                detail = [
                    f"{name} case {index} [{mode}] failed",
                    f"  source: {source}",
                    f"  exit: {code}",
                    f"  expected: {expected!r}",
                    f"  actual:   {stdout!r}",
                ]
                if stderr:
                    detail.append("  stderr: " + stderr.decode(errors="replace").strip())
                failures.append("\n".join(detail))

    print(f"differential oracle: {len(ALGORITHMS)} algorithms, "
          f"{len(work)} cases, {len(tasks)} executions")
    for algorithm, _ in built:
        checks = results[algorithm.name]
        passed = sum(checks)
        status = "PASS" if passed == len(checks) else "FAIL"
        print(
            f"  {algorithm.name:28} {algorithm.category:20} "
            f"{passed:2}/{len(checks):2} {status}"
        )

    if failures:
        print("\nFailures:\n", file=sys.stderr)
        for failure in failures[:20]:
            print(failure, file=sys.stderr)
        if len(failures) > 20:
            print(f"... {len(failures) - 20} more failures", file=sys.stderr)
        print(f"\ndifferential oracle: FAIL ({len(failures)} failed executions)",
              file=sys.stderr)
        print(f"generated programs: {temp_root}", file=sys.stderr)
        return 1

    if not args.keep:
        for _, _, _, source in work:
            source.unlink(missing_ok=True)
        temp_root.rmdir()
    else:
        print(f"generated programs kept in {temp_root}")

    total = sum(len(checks) for checks in results.values())
    print(f"differential oracle: PASS ({total} executions, "
          f"{len(work)} cases, {len(built)} algorithms)")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
