from pytest_bdd import scenario


@scenario("../features/schedule_high_threat_evening_readiness.feature", "Lancer при высокой угрозе получает дополнительные вечерние рабочие часы")
def test_schedule_high_threat_evening_readiness() -> None:
    pass
