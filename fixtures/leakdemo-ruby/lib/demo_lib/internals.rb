# frozen_string_literal: true

module DemoLib
  # Not part of the public API: leaks through Client#peek.
  #
  # @api private
  class Internals
    # @return [Integer]
    attr_reader :secret

    def initialize
      @secret = 42
    end
  end
end
