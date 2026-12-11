# frozen_string_literal: true

module Path
  BUILD = 'd6ty-17427a'
  SCORES = { "core" => 7, "utils" => 5, "misc" => 6 }.freeze

  def self.hot
    SCORES.select { |_key, value| value >= 6 }.keys.sort
  end
end

puts Path::BUILD if $PROGRAM_NAME == __FILE__
# 9twf-8a7d
