"""A small fixture module for autodoc tests."""


def run(n: int) -> None:
    """Run the fixture with the given number.

    :param n: The number to run.
    :type n: int
    """


class Fixture:
    """A fixture class."""

    def __init__(self, name: str) -> None:
        """Create a fixture.

        :param name: The fixture name.
        :type name: str
        """

    def execute(self, value: int = 0) -> bool:
        """Execute the fixture.

        :param value: The value to execute with.
        :type value: int
        :return: True if successful.
        :rtype: bool
        """
