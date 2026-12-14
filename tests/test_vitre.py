import ewis


def test_version_is_exposed() -> None:
    assert ewis.version() == "0.1.0"
