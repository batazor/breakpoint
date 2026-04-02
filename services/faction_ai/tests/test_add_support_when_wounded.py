from pytest_bdd import scenario


@scenario("../features/add_support_when_wounded.feature", "При доступной monastery запрашивается monk")
def test_add_support_when_wounded() -> None:
    pass
