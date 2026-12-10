import csv
import datetime


def read_from_file(filename: str, month: int = 0, day: int = 0) -> list[float]:
    """
    read temperature data from the file filename,
    read temperatures only for the month given as argument for month or alla months if month is 0
    (if no month given all months are included by default)
    Will skip the first `day` number of days of the year.
    """
    result_list = []
    # open the file and process it
    with open(filename, "r", newline="") as csv_file:
        _ok = 0
        # csv module will handle the comma-seperated values
        for line in csv.DictReader(csv_file):
            # NOTE: uncomment if you want to know how the line appears after interpreted by the csv module
            # print(line)

            if day > 0:
                day -= 1
            else:
                # find out if the current line matches the wanted month
                if (
                    month == 0
                    or datetime.date.fromisoformat(line.get("date") or "").month
                    == month
                ):
                    result_list.append(float(line.get("temp") or ""))
    return result_list
