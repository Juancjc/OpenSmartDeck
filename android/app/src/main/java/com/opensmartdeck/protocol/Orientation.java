package com.opensmartdeck.protocol;

public enum Orientation {
    PORTRAIT("portrait"),
    LANDSCAPE("landscape");

    private final String wireValue;

    Orientation(String wireValue) {
        this.wireValue = wireValue;
    }

    public String wireValue() {
        return wireValue;
    }

    public static Orientation fromWireValue(String value) {
        for (Orientation o : values()) {
            if (o.wireValue.equals(value)) {
                return o;
            }
        }
        throw new IllegalArgumentException("Unknown orientation: " + value);
    }
}
