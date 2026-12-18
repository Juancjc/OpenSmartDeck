package com.opensmartdeck.protocol;

import org.json.JSONObject;
import org.junit.Test;

import java.io.IOException;
import java.nio.charset.StandardCharsets;
import java.nio.file.Files;
import java.nio.file.Paths;

import static org.junit.Assert.assertEquals;
import static org.junit.Assert.assertNull;
import static org.junit.Assert.assertTrue;

public class MessageParserTest {

    private String fixture(String name) throws IOException {
        String dir = System.getProperty("protocolExamplesDir");
        return new String(Files.readAllBytes(Paths.get(dir, name)), StandardCharsets.UTF_8);
    }

    @Test
    public void parsesHelloFixture() throws Exception {
        ProtocolMessage msg = MessageParser.parse(fixture("hello.json"));
        assertTrue(msg instanceof HelloMessage);
        HelloMessage hello = (HelloMessage) msg;
        assertEquals(1, hello.protocolVersion);
        assertEquals("Android Tablet", hello.device.model);
        assertEquals(16, hello.device.apiLevel);
        assertEquals(Orientation.LANDSCAPE, hello.device.orientation);
    }

    @Test
    public void parsesConfigFixture() throws Exception {
        ProtocolMessage msg = MessageParser.parse(fixture("config.json"));
        assertTrue(msg instanceof ConfigMessage);
        ConfigMessage config = (ConfigMessage) msg;
        assertEquals(Orientation.LANDSCAPE, config.orientation);
        assertEquals(1000L, config.refreshIntervalMs);
    }

    @Test
    public void parsesSensorsFixtureWithAllValuesPresent() throws Exception {
        ProtocolMessage msg = MessageParser.parse(fixture("sensors.json"));
        assertTrue(msg instanceof SensorsMessage);
        SensorsMessage sensors = (SensorsMessage) msg;
        assertEquals(1790000000L, sensors.timestamp);
        assertEquals(35.2, sensors.data.cpuUsage, 0.0001);
        assertEquals(Long.valueOf(13926), sensors.data.ramUsedMb);
    }

    @Test
    public void sensorsDataDefaultsMissingFieldsToNull() throws Exception {
        String partial = "{\"type\":\"sensors\",\"timestamp\":1,\"data\":{\"cpu_usage\":12.0}}";
        ProtocolMessage msg = MessageParser.parse(partial);
        SensorsMessage sensors = (SensorsMessage) msg;
        assertEquals(12.0, sensors.data.cpuUsage, 0.0001);
        assertNull(sensors.data.gpuUsage);
        assertNull(sensors.data.ramUsedMb);
    }

    @Test
    public void parsesPingAndPongFixtures() throws Exception {
        assertTrue(MessageParser.parse(fixture("ping.json")) instanceof MessageParser.PingMessage);
        assertTrue(MessageParser.parse(fixture("pong.json")) instanceof MessageParser.PongMessage);
    }

    @Test
    public void roundTripsHelloThroughSerializeAndParse() throws Exception {
        DeviceInfo device = new DeviceInfo("Pixel", "9", 28, 1024, 600, 213, Orientation.PORTRAIT);
        HelloMessage original = new HelloMessage(1, device);
        String json = original.toJson().toString();
        ProtocolMessage parsed = MessageParser.parse(json);
        assertTrue(parsed instanceof HelloMessage);
        HelloMessage reparsed = (HelloMessage) parsed;
        assertEquals(original.protocolVersion, reparsed.protocolVersion);
        assertEquals(original.device.model, reparsed.device.model);
        assertEquals(original.device.orientation, reparsed.device.orientation);
    }

    @Test
    public void unknownMessageTypeReturnsNull() {
        assertNull(MessageParser.parse("{\"type\":\"touch_event\",\"x\":1,\"y\":2}"));
    }

    @Test
    public void malformedJsonReturnsNull() {
        assertNull(MessageParser.parse("not json"));
    }
}
