import json
import sys


def loadNotes(path):
    # read the notes file, or start with none
    try:
        with open(path) as file:
            return json.load(file)
    except FileNotFoundError:
        return []


def main():
    notes = loadNotes("notes.json")
    print(len(notes), "notes")
    return 0


if __name__ == "__main__":
    sys.exit(main())
