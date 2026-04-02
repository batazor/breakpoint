from pytest_bdd import scenario


@scenario("../features/start_human_gathers_food_when_starving.feature", "Один castle и один pawn при нулевой еде выбирают gather_food")
def test_start_human_gathers_food_when_starving() -> None:
    pass
