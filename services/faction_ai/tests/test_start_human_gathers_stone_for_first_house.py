from pytest_bdd import scenario


@scenario("../features/start_human_gathers_stone_for_first_house.feature", "Один castle и один pawn при нехватке камня выбирают gather_stone")
def test_start_human_gathers_stone_for_first_house() -> None:
    pass
