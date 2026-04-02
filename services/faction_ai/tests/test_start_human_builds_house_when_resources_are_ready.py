from pytest_bdd import scenario


@scenario("../features/start_human_builds_house_when_resources_are_ready.feature", "Один castle и один pawn при достаточных ресурсах выбирают house")
def test_start_human_builds_house_when_resources_are_ready() -> None:
    pass
