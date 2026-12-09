from mcp_gateway import main


def test_main_prints_a_greeting(capsys):
    main()
    assert capsys.readouterr().out
