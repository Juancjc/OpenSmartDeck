package com.opensmartdeck.protocol;

import org.json.JSONException;
import org.json.JSONObject;

public final class MessageParser {

    public static final class PingMessage implements ProtocolMessage {
        @Override
        public String type() {
            return "ping";
        }

        @Override
        public JSONObject toJson() throws JSONException {
            JSONObject obj = new JSONObject();
            obj.put("type", type());
            return obj;
        }
    }

    public static final class PongMessage implements ProtocolMessage {
        @Override
        public String type() {
            return "pong";
        }

        @Override
        public JSONObject toJson() throws JSONException {
            JSONObject obj = new JSONObject();
            obj.put("type", type());
            return obj;
        }
    }

    private MessageParser() {
    }

    /**
     * @return the parsed message, or null when the type is unrecognized or the payload is malformed.
     */
    public static ProtocolMessage parse(String json) {
        try {
            JSONObject obj = new JSONObject(json);
            String type = obj.getString("type");
            switch (type) {
                case "hello":
                    return HelloMessage.fromJson(obj);
                case "config":
                    return ConfigMessage.fromJson(obj);
                case "sensors":
                    return SensorsMessage.fromJson(obj);
                case "ping":
                    return new PingMessage();
                case "pong":
                    return new PongMessage();
                default:
                    return null;
            }
        } catch (JSONException e) {
            return null;
        }
    }
}
