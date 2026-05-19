package com.example.orders;

import com.example.orders.model.*;
import com.example.orders.service.OrderService;
import org.junit.jupiter.api.Test;
import org.junit.jupiter.api.BeforeEach;

import java.util.List;

import static org.junit.jupiter.api.Assertions.*;

class OrderServiceTest {
    private OrderService service;

    @BeforeEach
    void setUp() {
        service = new OrderService();
    }

    @Test
    void testCreateOrderSuccess() {
        CreateOrderRequest request = new CreateOrderRequest(
            "cust123",
            List.of(new OrderItem("prod1", 2, 1500)),
            "123 Test St"
        );

        Order order = service.createOrder(request);

        assertNotNull(order.getOrderId());
        assertEquals("confirmed", order.getStatus());
        assertEquals(3000, order.getTotalCents());
        assertEquals("cust123", order.getCustomerId());
        assertNull(order.getCancelledAt());
    }

    @Test
    void testCreateOrderValidationShortCustomerId() {
        CreateOrderRequest request = new CreateOrderRequest(
            "ab",
            List.of(new OrderItem("prod1", 1, 100)),
            "123 Test St"
        );

        assertThrows(IllegalArgumentException.class, () -> service.createOrder(request));
    }

    @Test
    void testCreateOrderValidationEmptyItems() {
        CreateOrderRequest request = new CreateOrderRequest(
            "cust123",
            List.of(),
            "123 Test St"
        );

        assertThrows(IllegalArgumentException.class, () -> service.createOrder(request));
    }

    @Test
    void testCreateOrderValidationInvalidQuantity() {
        CreateOrderRequest request = new CreateOrderRequest(
            "cust123",
            List.of(new OrderItem("prod1", 0, 100)),
            "123 Test St"
        );

        assertThrows(IllegalArgumentException.class, () -> service.createOrder(request));
    }

    @Test
    void testCreateOrderValidationNegativePrice() {
        CreateOrderRequest request = new CreateOrderRequest(
            "cust123",
            List.of(new OrderItem("prod1", 1, -100)),
            "123 Test St"
        );

        assertThrows(IllegalArgumentException.class, () -> service.createOrder(request));
    }

    @Test
    void testGetOrderNotFound() {
        assertTrue(service.getOrder("nonexistent").isEmpty());
    }

    @Test
    void testCreateAndGetOrder() {
        CreateOrderRequest request = new CreateOrderRequest(
            "cust123",
            List.of(new OrderItem("prod1", 3, 500)),
            "456 Main Ave"
        );

        Order created = service.createOrder(request);
        Order retrieved = service.getOrder(created.getOrderId()).orElseThrow();

        assertEquals(created.getOrderId(), retrieved.getOrderId());
        assertEquals(1500, retrieved.getTotalCents());
    }

    @Test
    void testCancelOrder() {
        CreateOrderRequest request = new CreateOrderRequest(
            "cust123",
            List.of(new OrderItem("prod1", 1, 999)),
            "789 Oak Blvd"
        );

        Order created = service.createOrder(request);
        boolean cancelled = service.cancelOrder(created.getOrderId());

        assertTrue(cancelled);
        Order retrieved = service.getOrder(created.getOrderId()).orElseThrow();
        assertEquals("cancelled", retrieved.getStatus());
        assertNotNull(retrieved.getCancelledAt());
    }

    @Test
    void testCancelAlreadyCancelled() {
        CreateOrderRequest request = new CreateOrderRequest(
            "cust123",
            List.of(new OrderItem("prod1", 1, 500)),
            "321 Pine Rd"
        );

        Order created = service.createOrder(request);
        service.cancelOrder(created.getOrderId());

        assertThrows(IllegalStateException.class, () -> service.cancelOrder(created.getOrderId()));
    }

    @Test
    void testCancelNotFound() {
        assertFalse(service.cancelOrder("nonexistent"));
    }

    @Test
    void testListOrders() {
        for (int i = 0; i < 5; i++) {
            service.createOrder(new CreateOrderRequest(
                "cust123",
                List.of(new OrderItem("prod1", 1, 100)),
                "Address"
            ));
        }

        List<Order> page = service.listOrders(3, 0);
        assertEquals(3, page.size());
        assertEquals(5, service.totalOrders());

        List<Order> page2 = service.listOrders(3, 3);
        assertEquals(2, page2.size());
    }

    @Test
    void testStatsAfterCreation() {
        service.createOrder(new CreateOrderRequest(
            "cust123",
            List.of(new OrderItem("prod1", 1, 100)),
            "Test Address"
        ));

        assertTrue(service.getTotalOrders() >= 1);
        assertTrue(service.getAvgProcessingMs() >= 0);
    }
}
