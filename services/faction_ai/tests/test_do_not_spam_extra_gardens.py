from pytest_bdd import scenario


@scenario("../features/do_not_spam_extra_gardens.feature", "При стабильной еде garden больше не должен быть верхним строительным приоритетом")
def test_do_not_spam_extra_gardens() -> None:
    pass
