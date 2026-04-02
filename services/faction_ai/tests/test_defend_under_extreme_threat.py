from pytest_bdd import scenario


@scenario("../features/defend_under_extreme_threat.feature", "При экстремальном давлении первым идёт defend и гарнизон башен")
def test_defend_under_extreme_threat() -> None:
    pass
