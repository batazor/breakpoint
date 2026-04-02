from pytest_bdd import scenario


@scenario("../features/schedule_low_rest_requires_sleep.feature", "Уставший pawn получает минимум десять часов сна")
def test_schedule_low_rest_requires_sleep() -> None:
    pass
