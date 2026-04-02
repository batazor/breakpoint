Feature: Генератор описаний
  Endpoint describe должен отдавать описание по входным данным и корректно сообщать об отсутствии backend.

  Scenario: Stubbed generator возвращает описание NPC
    Given генератор описаний отвечает стабом
    And запрос описания для NPC Ivar
    When клиент вызывает endpoint describe
    Then endpoint describe должен вернуть 200
    And описание должно содержать имя Ivar
    And модель ответа должна быть stub-qwen

  Scenario: Generator unavailable возвращает 503
    Given генератор описаний недоступен
    And запрос описания для NPC Ivar
    When клиент вызывает endpoint describe
    Then endpoint describe должен вернуть 503
    And ошибка должна говорить что backend недоступен
