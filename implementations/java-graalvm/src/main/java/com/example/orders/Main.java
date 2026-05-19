package com.example.orders;

import com.example.orders.resource.OrderResource;
import com.example.orders.service.OrderService;
import io.helidon.webserver.WebServer;
import io.helidon.webserver.http.HttpRouting;

import java.util.logging.Logger;

public class Main {
    private static final Logger LOGGER = Logger.getLogger(Main.class.getName());

    public static void main(String[] args) {
        int port = Integer.parseInt(System.getenv().getOrDefault("PORT", "3000"));

        OrderService orderService = new OrderService();

        WebServer server = WebServer.builder()
            .port(port)
            .routing(routing -> routing
                .register(new OrderResource(orderService))
            )
            .build();

        server.start();
        LOGGER.info("Starting Java order service on port " + port);

        Runtime.getRuntime().addShutdownHook(new Thread(server::stop));
    }
}
