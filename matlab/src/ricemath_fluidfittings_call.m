function result = ricemath_fluidfittings_call(name, varargin)
    % Call the MEX gateway after expanding compatible input arrays.
    % Copyright (c) 2026 Kevin J. Rice
    shape = zeros(1, 1);
    precision = 'double';
    for index = 1:numel(varargin)
        value = varargin{index};
        if ~(isa(value, 'double') || isa(value, 'single')) || ~isreal(value) || issparse(value)
            error('ricemath:fluidfittings:invalid_input', ...
                  'Inputs must be full real floating arrays');
        end
        shape = bsxfun(@plus, shape, zeros(size(value)));
        if isa(value, 'single')
            precision = 'single';
        end
    end
    for index = 1:numel(varargin)
        varargin{index} = cast(bsxfun(@plus, varargin{index}, shape), precision);
    end
    result = ricemath_fluidfittings_mex(name, varargin{:});
end
