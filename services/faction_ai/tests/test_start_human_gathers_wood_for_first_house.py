from pytest_bdd import scenario


@scenario("../features/start_human_gathers_wood_for_first_house.feature", "Один castle и один pawn при нехватке дерева выбирают gather_wood")
def test_start_human_gathers_wood_for_first_house() -> None:
    pass
