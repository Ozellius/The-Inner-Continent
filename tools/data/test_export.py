"""Tests of the data checks: each rule must catch what it is for, and let good text through.

    py -m unittest discover -s tools/data
"""

import unittest

from export import lint_text, rate_checks, snake, split_values, width_fault, words

PLACEHOLDERS = {"place", "species", "day"}


class ColumnKeys(unittest.TestCase):
    def test_brackets_and_apostrophes_go(self):
        self.assertEqual(snake("Priority (3 wins)"), "priority")
        self.assertEqual(snake("Team's own name (LP7c, PN6)"), "teams_own_name")
        self.assertEqual(snake("Hunting / fishing"), "hunting_fishing")


class Rows(unittest.TestCase):
    def test_a_comma_without_quotes_is_seen(self):
        header = ["ID", "Text", "Status"]
        self.assertIsNone(width_fault(header, ["H10", "Grows high, by the snow.", ""]))
        self.assertIn("H10", width_fault(header, ["H10", "Grows high", " by the snow.", ""]))
        self.assertIsNotNone(width_fault(header, ["H10", "Grows high."]))


class References(unittest.TestCase):
    def test_split_allow_extract(self):
        ref = {"split": "[;,]", "extract": r"^(\d+)(?:\s+edge)?$", "allow": ["Any"]}
        self.assertEqual(split_values("7; 8, 2 edge", ref), [7, 8, 2])
        self.assertEqual(split_values("Any", ref), [])
        self.assertEqual(split_values(None, ref), [])

    def test_skill_step(self):
        ref = {"extract": r"^(.+?)\s+<?\s*\d+\+?$"}
        self.assertEqual(split_values("Tracking and hunting 20+", ref), ["Tracking and hunting"])
        self.assertEqual(split_values("Hiking <20", ref), ["Hiking"])


class WritingLint(unittest.TestCase):
    def check(self, text, lint=None, row=None):
        return lint_text(text, lint, row or {}, PLACEHOLDERS)

    def test_shared_rules(self):
        self.assertEqual(self.check("Day {day}, and {place} again."), [])
        self.assertTrue(any("placeholder {ex}" in p for p in self.check("Still thinking of {ex}.")))
        self.assertTrue(any("Then" in p for p in self.check("We ate. Then we slept.")))

    def test_thoughts(self):
        self.assertEqual(self.check("My stomach's growling.", "thoughts"), [])
        self.assertEqual(self.check("Do I even want to go back?", "thoughts"), [])
        self.assertTrue(self.check("Find a spot for the night.", "thoughts"))
        self.assertTrue(self.check("Summit.", "thoughts"))
        self.assertEqual(self.check("Wow.", "thoughts"), [])
        self.assertTrue(self.check("one two three four five six seven eight nine ten eleven twelve thirteen", "thoughts"))

    def test_look(self):
        self.assertEqual(self.check("It's a marmot, fat for winter.", "look", {"Kind": "Look"}), [])
        self.assertTrue(self.check("I see a marmot.", "look", {"Kind": "Look"}))

    def test_no_marked_keywords(self):
        # (the player reads to find what matters: nothing stands out; user, 30 Dec)
        lint = lambda t: lint_text(t, "look", {"Kind": "Look"}, {"cm"})
        self.assertEqual(lint("The ice is thin here, dry there. About {cm} cm."), [])
        self.assertTrue(lint("The ice is {bad:thin} here."))

    def test_journal(self):
        good = "I walked along the river all morning and found a dry place to sleep."
        self.assertEqual(self.check(good, "journal"), [])
        self.assertTrue(self.check("Rain. I walked all day long in it, soaked.", "journal"))

    def test_rates(self):
        texts = ["Bigger than a house."] * 2 + ["A plain line."] * 28
        self.assertTrue(rate_checks("x", texts, None))
        self.assertEqual(rate_checks("x", texts[1:], None), [])


if __name__ == "__main__":
    unittest.main()
