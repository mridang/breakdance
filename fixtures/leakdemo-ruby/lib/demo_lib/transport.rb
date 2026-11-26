# frozen_string_literal: true

module DemoLib
  # A public transport interface exposed through the client constructor.
  module Transport
    # @param url [String]
    # @return [Response]
    def send_request(url)
      raise NotImplementedError
    end
  end
end
