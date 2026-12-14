import ruo_window


def test_version_is_exposed() -> None:
    assert ruo_window.version() == "0.1.0"
