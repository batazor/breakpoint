from pytest_bdd import scenario


@scenario("../features/schedule_monk_support_window.feature", "Monk получает минимум шесть рабочих часов днём")
def test_schedule_monk_support_window() -> None:
    pass
