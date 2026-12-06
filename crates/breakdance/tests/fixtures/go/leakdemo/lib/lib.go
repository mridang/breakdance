// Package lib is the public API under test.
package lib

import (
	"example.com/dep"
	"example.com/lib/internal/store"
)

// Response is a public result type.
type Response struct{ Status int }

// state is an unexported type.
type state struct{ n int }

// Transport sends requests.
type Transport interface {
	Do(path string) Response
}

// Client is the public entry point.
type Client struct{ t Transport }

// NewClient builds a Client.
func NewClient(t Transport) *Client { return &Client{t: t} }

// Fetch returns a public type (fine).
func (c *Client) Fetch() Response { return Response{} }

// Peek leaks an unexported type.
func (c *Client) Peek() *state { return &state{} }

// Headers leaks an external type.
func (c *Client) Headers() dep.Headers { return nil }

// Store leaks a type from an internal package.
func (c *Client) Store() *store.Store { return nil }
