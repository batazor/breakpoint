from pytest_bdd import scenario


@scenario("../features/unlock_melee_training.feature", "Сначала строятся barracks, потом запрашиваются новые мили-юниты")
def test_unlock_melee_training() -> None:
    pass
