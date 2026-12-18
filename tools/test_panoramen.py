# SPDX-License-Identifier: AGPL-3.0-or-later
# /// script
# requires-python = ">=3.11"
# dependencies = []
# ///
"""Prüft die Kontrolle der Kappazunder-Lieferung mit synthetischen Daten."""

import io
import tempfile
import unittest
import zipfile
from pathlib import Path

import panoramen


class Lieferung(unittest.TestCase):
    def setUp(self):
        tmp = tempfile.TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        self.root = Path(tmp.name)
        self.selection = panoramen.selection(io.StringIO(
            "bildname,los,trajektorie,gruppe\nTEST.jpg,6A,12,15-m-Korridor\n"
            "RAND.jpg,6B,32,Rand\n"
        ))

    def archive(self, sensor, part=1, track=12):
        file = self.root / f"6A/Bild-Rohdaten/Trajektorie_{track}/Sensor_{sensor}/teil{part}.zip"
        file.parent.mkdir(parents=True, exist_ok=True)
        with zipfile.ZipFile(file, "w", zipfile.ZIP_DEFLATED) as z:
            z.writestr("Fotos/test.JPG", b"test")
        return file

    def test_six_sensors_per_name_and_separate_missing_margin(self):
        for sensor in range(6):
            self.archive(sensor)
        issues = panoramen.audit(self.selection, set(), self.root)
        self.assertEqual(list(issues), ["rand.jpg"])
        self.assertIn("0/6", issues["rand.jpg"])

    def test_duplicate_and_wrong_track_do_not_complete_the_cube(self):
        for sensor in range(5):
            self.archive(sensor)
        self.archive(3, part=2)
        self.archive(5, track=13)
        issue = panoramen.audit(self.selection, set(), self.root)["test.jpg"]
        for symptom in ("5/6", "doppelt", "Trajektorie"):
            self.assertIn(symptom, issue)

    def test_redactions_block_an_otherwise_complete_panorama(self):
        for sensor in range(6):
            self.archive(sensor)
        blocked = panoramen.redactions(io.StringIO(
            "Id;Epoche;Los;Trajektorie;Bildname;Zeitstempel;Kommentar\n"
            "1;2020;6A;12;TeSt.JPG;01.10.2026;neu\n"
        ))
        self.assertIn("Verpixelung", panoramen.audit(self.selection, blocked, self.root)["test.jpg"])

    def test_rejects_empty_data_and_error_pages(self):
        for contents in ("<html>Fehler</html>", "Los;Trajektorie;Bildname\n6A;12;\n"):
            with self.assertRaises(ValueError):
                panoramen.redactions(io.StringIO(contents))
        with self.assertRaises(ValueError):
            panoramen.selection(io.StringIO("bildname,los,trajektorie,gruppe\n"))

    def test_broken_zip_fails_instead_of_reporting_complete(self):
        self.archive(0).write_bytes(b"abgebrochen")
        with self.assertRaises(zipfile.BadZipFile):
            panoramen.audit(self.selection, set(), self.root)

    def test_corrupted_member_requires_crc_check(self):
        path = self.root / "Trajektorie_12/Sensor_1.zip"
        path.parent.mkdir()
        with zipfile.ZipFile(path, "w") as archive:
            archive.writestr("TEST.jpg", b"unversehrt")
        path.write_bytes(path.read_bytes().replace(b"unversehrt", b"beschaedgt"))
        with self.assertRaises(zipfile.BadZipFile):
            panoramen.audit(self.selection, set(), self.root, crc=True)

    def test_malformed_table_row_is_rejected(self):
        with self.assertRaises(ValueError):
            panoramen.redactions(io.StringIO("Los;Trajektorie;Bildname\n6A;12\n"))

    def test_wrong_lot_is_not_a_valid_face(self):
        self.archive(1).parents[3].rename(self.root / "6B")
        issue = panoramen.audit(self.selection, set(), self.root)["test.jpg"]
        self.assertIn("Los", issue)
        self.assertIn("0/6", issue)


if __name__ == "__main__":
    unittest.main()
