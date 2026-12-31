"""MicroPython's `machine`, as much of it as firmware/ferisc.py uses."""


class Pin:
    # ttboard/pins/gpio_map_dbv3.py
    UI_IN0, UO_OUT0 = 17, 33
    _pins = {}

    def __new__(cls, gpio):
        if gpio not in cls._pins:
            pin = super().__new__(cls)
            pin.id = gpio
            cls._pins[gpio] = pin
        return cls._pins[gpio]
