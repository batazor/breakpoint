from pytest_bdd import scenario


@scenario("../features/describe_generator.feature", "Stubbed generator возвращает описание NPC")
def test_stubbed_description_generator_returns_description() -> None:
    pass


@scenario("../features/describe_generator.feature", "Generator unavailable возвращает 503")
def test_unavailable_description_generator_returns_503() -> None:
    pass
