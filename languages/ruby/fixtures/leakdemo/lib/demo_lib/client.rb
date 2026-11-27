# frozen_string_literal: true

module DemoLib
  # Public client with one internal leak and one external leak.
  class Client
    # @param transport [Transport]
    def initialize(transport)
      @transport = transport
    end

    # @return [Response]
    def fetch
      Response.new
    end

    # @return [Internals]
    def peek
      Internals.new
    end

    # @return [Dep::Headers]
    def headers
      Dep::Headers.new
    end
  end
end
