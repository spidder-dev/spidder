from spidder.testing import click, press, render

from app import GOALS, REGIONS, SALES, SalesDashboard, change, describe, figures, number


def pick(screen, region):
    click(screen.find(role="tab", name=region))


def test_numbers_read_as_people_write_them():
    assert number(12345.6) == "12,346"
    assert number(12345.6, "$") == "$12,346"
    assert number(84.7, "$", cents=True) == "$84.70"
    assert change(110, 100) == 10.0
    assert change(90, 100) == -10.0


def test_the_regions_add_up_to_the_whole():
    whole = figures("World")
    for key in ["sales", "sales_before", "sales_goal", "orders", "orders_before", "orders_goal"]:
        assert whole[key] == sum([figures(region)[key] for region in REGIONS[1:]])


def test_every_part_of_the_page_adds_up_to_the_same_sales():
    for region in REGIONS:
        data = figures(region)
        assert sum([row["this"] for row in data["months"]]) == data["sales"]
        assert sum([row["sales"] for row in data["channels"]]) == data["sales"]
        assert sum([row["sales"] for row in data["quarters"]]) == data["sales"]
        assert sum([row["goal"] for row in data["quarters"]]) == data["sales_goal"]


def test_the_cards_show_the_number_its_change_and_its_goal():
    screen = render(SalesDashboard())
    assert screen.has(text="$1,186,300")
    assert "26.9% vs the year before" in screen.text
    assert "Goal $1,220,000" in screen.text
    assert "97% of goal" in screen.text
    assert screen.has(text="$33,700 to go")
    assert screen.has(text="209 over")


def test_picking_a_region_changes_everything():
    screen = render(SalesDashboard())
    pick(screen, "Asia")
    assert screen.find(role="tab", name="Asia").attr("aria-selected") == "true"
    assert screen.has(text="$236,200")
    assert screen.has(text="$31,800 to go")
    assert "Partners the biggest channel, with 43% of sales" in screen.text
    assert screen.has(role="figure", name="Sales by channel, Asia")
    assert screen.has(role="group", name="Sales against goal, Asia: 4 goals. The arrow keys read each one.")
    assert "$1,186,300" not in screen.text


def test_a_goal_that_is_met_says_so():
    screen = render(SalesDashboard())
    pick(screen, "Europe")
    assert screen.has(text="$15,900 over")
    assert "Goal met" in screen.text
    assert "$15,900 over the year's sales goal." in describe(figures("Europe"))


def test_the_arrow_keys_read_each_quarter():
    screen = render(SalesDashboard())
    press(screen.find(role="group", name="Sales against goal, World: 4 goals. The arrow keys read each one."), "Home")
    assert "Dec – Feb: $271,100 of a $260,000 goal, 104%" in screen.text
