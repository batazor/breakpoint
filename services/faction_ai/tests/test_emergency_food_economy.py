from pytest_bdd import scenario


@scenario("../features/emergency_food_economy.feature", "При голоде первым строится огород")
def test_emergency_food_economy() -> None:
    pass
