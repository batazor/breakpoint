from pytest_bdd import scenario


@scenario("../features/schedule_pawn_free_time.feature", "Pawn получает минимум два часа свободного времени")
def test_schedule_pawn_free_time() -> None:
    pass
