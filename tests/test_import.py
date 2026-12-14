import vitre


def test_version_is_exposed() -> None:
    assert vitre.version() == "0.1.0"
