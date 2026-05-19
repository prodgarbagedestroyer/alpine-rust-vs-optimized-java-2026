package com.example.orders.resource;

import com.example.orders.model.*;
import com.example.orders.service.OrderService;
import io.helidon.http.Status;
import io.helidon.webserver.http.HttpRules;
import io.helidon.webserver.http.HttpService;
import io.helidon.webserver.http.ServerRequest;
import io.helidon.webserver.http.ServerResponse;

import java.time.Instant;
import java.util.List;

public class OrderResource implements HttpService {
    private final OrderService orderService;
    private final Instant startTime;

    public OrderResource(OrderService orderService) {
        this.orderService = orderService;
        this.startTime = Instant.now();
    }

    @Override
    public void routing(HttpRules rules) {
        rules
            .get("/health", this::health)
            .post("/api/orders", this::createOrder)
            .get("/api/orders", this::listOrders)
            .get("/api/orders/{id}", this::getOrder)
            .post("/api/orders/{id}/cancel", this::cancelOrder)
            .get("/api/stats", this::stats);
    }

    private void health(ServerRequest req, ServerResponse res) {
        long uptimeMs = java.time.Duration.between(startTime, Instant.now()).toMillis();
        res.send(new HealthResponse("ok", uptimeMs));
    }

    private void createOrder(ServerRequest req, ServerResponse res) {
        try {
            CreateOrderRequest body = req.content().as(CreateOrderRequest.class);
            Order order = orderService.createOrder(body);
            res.status(Status.CREATED_201);
            res.send(OrderResponse.fromOrder(order));
        } catch (IllegalArgumentException e) {
            res.status(Status.BAD_REQUEST_400);
            res.send(new ErrorResponse(e.getMessage()));
        } catch (Exception e) {
            res.status(Status.UNSUPPORTED_MEDIA_TYPE_415);
            res.send(new ErrorResponse("malformed request"));
        }
    }

    private void getOrder(ServerRequest req, ServerResponse res) {
        String id = req.path().pathParameters().get("id");
        orderService.getOrder(id)
            .map(OrderResponse::fromOrder)
            .ifPresentOrElse(
                r -> res.send(r),
                () -> {
                    res.status(Status.NOT_FOUND_404);
                    res.send(new ErrorResponse("order not found"));
                }
            );
    }

    private void listOrders(ServerRequest req, ServerResponse res) {
        int limit = Integer.parseInt(req.query().first("limit").orElse("20"));
        int offset = Integer.parseInt(req.query().first("offset").orElse("0"));
        limit = Math.min(limit, 100);

        List<Order> orders = orderService.listOrders(limit, offset);
        List<OrderResponse> responses = orders.stream()
            .map(OrderResponse::fromOrder)
            .toList();

        res.send(new OrderListResponse(responses, orderService.totalOrders(), limit, offset));
    }

    private void cancelOrder(ServerRequest req, ServerResponse res) {
        String id = req.path().pathParameters().get("id");
        try {
            boolean cancelled = orderService.cancelOrder(id);
            if (cancelled) {
                Order order = orderService.getOrder(id).orElseThrow();
                res.send(new CancelResponse(
                    order.getOrderId(),
                    order.getStatus(),
                    order.getCancelledAt().toString()
                ));
            } else {
                res.status(Status.NOT_FOUND_404);
                res.send(new ErrorResponse("order not found"));
            }
        } catch (IllegalStateException e) {
            res.status(Status.CONFLICT_409);
            res.send(new ErrorResponse(e.getMessage()));
        }
    }

    private void stats(ServerRequest req, ServerResponse res) {
        long uptimeSeconds = java.time.Duration.between(startTime, Instant.now()).getSeconds();
        res.send(new StatsResponse(
            orderService.getTotalOrders(),
            orderService.getAvgProcessingMs(),
            uptimeSeconds
        ));
    }
}
